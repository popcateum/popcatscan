import {
  FetchRequest, Interface, JsonRpcProvider, ZeroAddress, dnsEncode, getAddress, id, isHexString,
  namehash, toQuantity,
} from 'ethers';
import { pnsName, supportsPns, type PnsNetwork } from '../pns.ts';
import { systemAddress } from '../protocol-address.ts';

const genesis = '0x07fd751edea3b3a2d790002e4712b14e2d0e43670f25952d4734ee31b526fa1b';
const universal = '0xB9B2124B46882551dfb89405AFf27E45Cd861ae3';
const registry = '0x2702D2dAE28099d63105aC0e3501E366a9B8A27B';
const resolver = '0x694171E85E1F12E570F8E943AD3c6215e54114eb';
const market = '0xAE4A78904Ec27CF1F1073Df97d1A391c6D5cA649';
const coin = 0x80000000 + 1213;
const abi = new Interface([
  'function resolve(bytes,bytes) view returns (bytes,address)',
  'function reverse(bytes,uint256) view returns (string,address,address)',
  'function addr(bytes32,uint256) view returns (bytes)',
  'function listing(string) view returns (address,uint128)',
  'function getStatus(uint256) view returns (uint8)',
  'function zones(address) view returns (address,string,string,address)',
]);
type Party = { from: string; to: string | null };
type Lookup = { name: string; address: string } | { issue: string };

export function createPns(rpc: Pick<JsonRpcProvider, 'send'>) {
  const cache = new Map<string, { until: number; result: Promise<string | null> }>();
  let head: Promise<string> | undefined;
  async function snapshot() {
    const [chain, first, height] = await Promise.all([
      rpc.send('eth_chainId', []),
      rpc.send('eth_getBlockByNumber', ['0x0', false]),
      rpc.send('eth_blockNumber', []),
    ]);
    if (Number(chain) !== 1213 || first?.hash !== genesis) throw new Error('Unexpected PNS chain');
    return toQuantity(height);
  }
  function block() {
    return head ??= snapshot().finally(() => { head = undefined; });
  }
  async function read(at: string, to: string, method: string, args: unknown[]) {
    const data = abi.encodeFunctionData(method, args);
    const result = await rpc.send('eth_call', [{ to, data, gas: '0x1e8480' }, at]);
    return abi.decodeFunctionResult(method, result);
  }
  async function forward(name: string, at: string) {
    const data = abi.encodeFunctionData('addr', [namehash(name), coin]);
    const [result, source] = await read(at, universal, 'resolve', [dnsEncode(name), data]);
    const [address] = abi.decodeFunctionResult('addr', result);
    if (!isHexString(address, 20) || address === ZeroAddress) return null;
    // Child registries have their own resolvers. Follow the active market path from the root.
    let zone = registry, expected = resolver;
    for (const label of name.split('.').slice(1, -2).reverse()) {
      const [[child], [status]] = await Promise.all([
        read(at, zone, 'listing', [label]),
        read(at, zone, 'getStatus', [id(label)]),
      ]);
      if (child === ZeroAddress || status !== 2n) return null;
      const [parent, leaf, , childResolver] = await read(at, market, 'zones', [child]);
      if (parent !== zone || leaf !== label) return null;
      zone = child;
      expected = childResolver;
    }
    return source !== ZeroAddress && source === expected ? getAddress(address) : null;
  }
  async function primary(address: string, at: string) {
    const [raw] = await read(at, universal, 'reverse', [address, coin]);
    const name = pnsName(raw);
    if (!name || raw !== name) return null;
    return (await forward(name, at))?.toLowerCase() === address ? name : null;
  }
  async function lookup(network: PnsNetwork, query: string): Promise<Lookup> {
    if (!supportsPns(network)) return { issue: 'PNS lookup requires live Popcateum mainnet data.' };
    const name = pnsName(query);
    const address = query.toLowerCase();
    if (!name && !isHexString(address, 20))
      return { issue: 'Enter a valid .popcat.me name. Address-like labels are not supported.' };
    try {
      const at = await block();
      if (name) {
        const to = await forward(name, at);
        if (to) return { name, address: to };
      } else {
        const verified = await primary(address, at);
        if (verified) return { name: verified, address: getAddress(address) };
      }
    } catch (err) {
      if ((err as { code?: string }).code !== 'CALL_EXCEPTION')
        return { issue: 'PNS lookup is temporarily unavailable. Please try again.' };
    }
    return { issue: name ? 'No active POP address for this name.' : 'No verified primary PNS name.' };
  }

  // Only current, forward-confirmed primary names are displayed on historical transactions.
  async function names(network: PnsNetwork, rows: Party[], account?: string) {
    const labels: Record<string, string> = {};
    if (!supportsPns(network)) return labels;
    const addresses = new Set([account, ...rows.flatMap((tx) => [tx.from, tx.to])]);
    await Promise.all([...addresses].map(async (raw) => {
      const key = raw?.toLowerCase();
      if (!key || !isHexString(key, 20) || key === ZeroAddress || key === systemAddress) return;
      let entry = cache.get(key);
      if (!entry || entry.until <= Date.now()) {
        if (cache.size >= 4096) cache.delete(cache.keys().next().value!);
        const result = block().then((at) => primary(key, at)).catch(() => null);
        entry = { until: Date.now() + 30_000, result };
        cache.set(key, entry);
      }
      const name = await entry.result;
      if (name) labels[key] = name;
    }));
    return labels;
  }
  return { lookup, names };
}

const request = new FetchRequest(process.env.PNS_RPC_URL || 'https://dataseed.popcateum.org');
request.timeout = 3500;
request.setThrottleParams({ maxAttempts: 1 });
export const pns = createPns(new JsonRpcProvider(request, 1213, {
  staticNetwork: true, batchMaxCount: 32,
}));
