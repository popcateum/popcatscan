import assert from 'node:assert/strict';
import test from 'node:test';
import { Interface, ZeroAddress, dnsEncode, getAddress, namehash } from 'ethers';
import { pnsName } from '../src/lib/pns.ts';
import { createPns } from '../src/lib/server/pns.ts';

const mainnet = { chainId: 1213, dataMode: 'live' };
const genesis = '0x07fd751edea3b3a2d790002e4712b14e2d0e43670f25952d4734ee31b526fa1b';
const universal = '0xB9B2124B46882551dfb89405AFf27E45Cd861ae3';
const registry = '0x2702D2dAE28099d63105aC0e3501E366a9B8A27B';
const resolver = '0x694171E85E1F12E570F8E943AD3c6215e54114eb';
const account = '0x' + 'ab'.repeat(20);
const other = '0x' + '12'.repeat(20);
const abi = new Interface([
  'function resolve(bytes,bytes) view returns (bytes,address)',
  'function reverse(bytes,uint256) view returns (string,address,address)',
  'function addr(bytes32,uint256) view returns (bytes)',
  'function listing(string) view returns (address,uint128)',
  'function getStatus(uint256) view returns (uint8)',
  'function zones(address) view returns (address,string,string,address)',
]);

function fixture({ name = 'alice.popcat.me', to = account, source = resolver, hash = genesis, status = 2 } = {}) {
  const calls = [];
  const rpc = {
    async send(method, params) {
      calls.push(method);
      if (method === 'eth_getBlockByNumber') return { hash };
      if (method === 'eth_chainId') return '0x4bd';
      if (method === 'eth_blockNumber') return '0x910000';
      const [tx, at] = params;
      assert.equal(at, '0x910000');
      const call = abi.parseTransaction(tx);
      const reply = (args) => abi.encodeFunctionResult(call.name, args);
      if (call.name === 'getStatus') return reply([status]);
      if (call.name === 'listing') {
        assert.equal(tx.to, registry);
        assert.equal(call.args[0], 'alice');
        return reply([other, 0n]);
      }
      if (call.name === 'zones') {
        assert.equal(call.args[0], other);
        return reply([registry, 'alice', 'alice.popcat.me', other]);
      }
      assert.equal(tx.to, universal);
      if (call.name === 'reverse') {
        assert.equal(call.args[1], 2147484861n);
        return reply([name, resolver, ZeroAddress]);
      }
      assert.equal(call.name, 'resolve');
      assert.equal(call.args[0], dnsEncode(name));
      assert.equal(call.args[1], abi.encodeFunctionData('addr', [namehash(name), 2147484861]));
      return reply([abi.encodeFunctionResult('addr', [to]), source]);
    },
  };
  return { ...createPns(rpc), calls };
}

test('full PNS names resolve using POP records, including Hangul and market subnames', async () => {
  for (const name of ['alice.popcat.me', '고양이.popcat.me', '고양이.alice.popcat.me']) {
    const pns = fixture({ name, source: name.split('.').length > 3 ? other : resolver });
    assert.deepEqual(await pns.lookup(mainnet, name.toUpperCase()), { name, address: getAddress(account) });
    assert.deepEqual(await pns.lookup(mainnet, account), { name, address: getAddress(account) });
  }
});

test('only forward-confirmed primary names label addresses, without duplicate calls per row', async () => {
  const pns = fixture();
  const rows = [{ from: account, to: getAddress(account) }, { from: account, to: null }];
  const results = await Promise.all([pns.names(mainnet, rows, account), pns.names(mainnet, rows)]);
  for (const result of results) assert.deepEqual(result, { [account]: 'alice.popcat.me' });
  assert.equal(pns.calls.filter((call) => call === 'eth_call').length, 2);
  for (const bad of [
    { name: '' }, { name: '0x1234ab.popcat.me' }, { name: 'alice.eth' },
    { to: other }, { to: ZeroAddress }, { to: '0x' }, { to: '0x01' }, { source: other },
    { name: 'bob.alice.popcat.me', source: resolver }, { hash: 'wrong-chain' },
    { name: 'bob.alice.popcat.me', source: other, status: 0 },
  ]) assert.deepEqual(await fixture(bad).names(mainnet, rows), {});
});

test('untrusted names, non-live data and other networks never trigger a PNS RPC request', async () => {
  const pns = fixture();
  for (const input of [
    account + '.popcat.me', '0x1234-abcd.alice.popcat.me', 'alice.popcat.me.org',
    'alice', 'popcat.me', 'x..popcat.me', 'ab--cd.popcat.me', 'a'.repeat(64) + '.popcat.me',
    'alice\u200b.popcat.me', 'https://alice.popcat.me',
  ]) {
    assert.equal(pnsName(input), null);
    assert.ok((await pns.lookup(mainnet, input)).issue);
  }
  for (const network of [null, { ...mainnet, chainId: 1 }, { ...mainnet, dataMode: 'demo' }]) {
    assert.deepEqual(await pns.names(network, [], account), {});
    assert.ok((await pns.lookup(network, 'alice.popcat.me')).issue);
  }
  assert.equal(pns.calls.length, 0);
});

test('RPC outages retain ordinary address pages and return a useful search error', async () => {
  const pns = createPns({ async send() { throw new Error('offline'); } });
  assert.deepEqual(await pns.names(mainnet, [], account), {});
  assert.match((await pns.lookup(mainnet, 'alice.popcat.me')).issue, /unavailable/);
});
