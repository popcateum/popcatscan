import {
  AbiCoder,
  FunctionFragment,
  Interface,
  type JsonFragment,
  type JsonFragmentType,
  type ParamType,
} from 'ethers/abi';
import { getAddress } from 'ethers/address';
import { id } from 'ethers/hash';
import { parseEther, toQuantity } from 'ethers/utils';

export type Mode = 'read' | 'write';
export interface ContractTarget {
  address: string;
  abiAddress: string;
  codeHash: string;
  genesisHash: string;
  chainId: number;
  proxy: boolean;
}
export interface Method {
  name: string;
  signature: string;
  selector: string;
  inputs: readonly ParamType[];
  outputs: readonly ParamType[];
  payable: boolean;
  kind: 'function' | 'receive' | 'fallback';
}
export interface Wallet {
  request(args: { method: string; params?: unknown[] }): Promise<unknown>;
  on?(event: string, listener: () => void): void;
  removeListener?(event: string, listener: () => void): void;
}
export interface Output {
  name: string;
  type: string;
  value: string;
  address: boolean;
}
const coder = AbiCoder.defaultAbiCoder();

function abiType(param: JsonFragmentType): string {
  if (param.type?.startsWith('tuple'))
    return '(' + (param.components ?? []).map(abiType).join(',') + ')' + param.type.slice(5);
  return param.type!;
}

// Solidity external function pointers are encoded as an address and selector (bytes24).
// Keep "function" in the canonical signature used for the method selector.
function wireType(param: JsonFragmentType): JsonFragmentType {
  return {
    ...param,
    type: param.type?.replace(/^function(?=\[|$)/, 'bytes24'),
    components: param.components?.map(wireType),
  };
}

export function contractMethods(abi: unknown[], mode: Mode): Method[] {
  const methods: Method[] = [];
  for (const element of abi as JsonFragment[]) {
    if (element.type === 'function') {
      const fragment = FunctionFragment.from({
        ...element,
        inputs: element.inputs?.map(wireType),
        outputs: element.outputs?.map(wireType),
      });
      if (fragment.constant !== (mode === 'read')) continue;
      const signature = element.name + '(' + (element.inputs ?? []).map(abiType).join(',') + ')';
      methods.push({
        name: fragment.name,
        signature,
        selector: id(signature).slice(0, 10),
        inputs: fragment.inputs,
        outputs: fragment.outputs,
        payable: fragment.payable,
        kind: 'function',
      });
    } else if (mode === 'write' && (element.type === 'receive' || element.type === 'fallback')) {
      methods.push({
        name: element.type,
        signature: element.type + '()',
        selector: '',
        inputs: [],
        outputs: [],
        payable: element.stateMutability === 'payable' || element.payable === true,
        kind: element.type,
      });
    }
  }
  return methods.sort((a, b) => a.signature.localeCompare(b.signature));
}

function parseValue(type: ParamType, value: unknown): unknown {
  if (type.isArray()) {
    if (!Array.isArray(value) || (type.arrayLength >= 0 && value.length !== type.arrayLength)) {
      throw new Error('Expected ' + type.format('sighash') + ' as a JSON array.');
    }
    return value.map((v) => parseValue(type.arrayChildren, v));
  }
  if (type.isTuple()) {
    if (!Array.isArray(value) || value.length !== type.components.length) {
      throw new Error('Enter a JSON array in the tuple order ' + type.format('full') + '.');
    }
    return type.components.map((child, i) => parseValue(child, value[i]));
  }
  if (type.type === 'string') {
    if (typeof value !== 'string') throw new Error('Expected a string.');
    return value;
  }
  if (type.type === 'bool') {
    if (value === true || value === 'true') return true;
    if (value === false || value === 'false') return false;
    throw new Error('Select true or false.');
  }
  if (type.type === 'address') {
    if (typeof value !== 'string') throw new Error('Enter an EVM address.');
    return getAddress(value);
  }
  if (/^u?int\d+$/.test(type.type)) {
    if (typeof value === 'number' && !Number.isSafeInteger(value))
      throw new Error('Put large integers in JSON quotes to keep their exact value.');
    if (!/^(?:-?\d+|0x[0-9a-f]+)$/i.test(String(value)))
      throw new Error('Enter a whole number in base units.');
    return BigInt(String(value));
  }
  if (typeof value !== 'string' || !/^0x(?:[0-9a-f]{2})*$/i.test(value))
    throw new Error('Enter hexadecimal bytes starting with 0x.');
  return value;
}

export function parseArgument(type: ParamType, raw: string): unknown {
  const value = type.isArray() || type.isTuple()
    ? JSON.parse(raw)
    : type.type === 'string' ? raw : raw.trim();
  return parseValue(type, value);
}

export function calldata(
  method: Method,
  inputs: string[],
  fallback: string,
  abi: unknown[],
): string {
  if (method.kind === 'receive') return '0x';
  if (method.kind === 'fallback') {
    const data = fallback.trim() || '0x';
    if (!/^0x(?:[\da-f]{2})*$/i.test(data))
      throw new Error('Enter hexadecimal calldata starting with 0x.');
    if (data === '0x' && abi.some((e) => (e as JsonFragment).type === 'receive'))
      throw new Error('Use receive() for empty calldata.');
    const dispatch = data.slice(0, 10).toLowerCase();
    if (
      data.length >= 10 &&
      (abi as JsonFragment[]).some(
        (e) =>
          e.type === 'function' &&
          id(e.name + '(' + (e.inputs ?? []).map(abiType).join(',') + ')').slice(0, 10) ===
            dispatch,
      )
    )
      throw new Error('This selector belongs to a named function. Use its form.');
    return data;
  }
  const values = method.inputs.map((type, i) => {
    const raw = inputs[i] ?? '';
    try {
      return parseArgument(type, raw);
    } catch (e) {
      throw new Error((type.name || 'Argument ' + (i + 1)) + ' · ' + errorMessage(e));
    }
  });
  return method.selector + coder.encode(method.inputs, values).slice(2);
}

export function decodeOutputs(method: Method, raw: string): Output[] {
  const values = coder.decode(method.outputs, raw);
  return method.outputs.map((type, i) => {
    const value = values[i];
    const nested = type.isTuple() || type.isArray();
    return {
      name: type.name || 'Result' + (method.outputs.length > 1 ? ' ' + (i + 1) : ''),
      type: type.format('sighash'),
      address: type.type === 'address',
      value: nested
        ? JSON.stringify(value, (_, v) => (typeof v === 'bigint' ? v.toString() : v), 2)
        : String(value),
    };
  });
}

export function nativeValue(amount: string) {
  if (!amount.trim()) return '0x0';
  if (!/^(?:\d+(?:\.\d*)?|\.\d+)$/.test(amount.trim()))
    throw new Error('Enter a positive native amount or zero.');
  const wei = parseEther(amount.trim());
  if (wei >= 1n << 256n) throw new Error('The amount exceeds the maximum transaction value.');
  return toQuantity(wei);
}

export function errorMessage(e: unknown): string {
  if (e && typeof e === 'object' && 'code' in e && e.code === 4001)
    return 'The wallet request was declined.';
  if (e && typeof e === 'object' && 'shortMessage' in e && typeof e.shortMessage === 'string')
    return e.shortMessage;
  if (e && typeof e === 'object' && 'message' in e && typeof e.message === 'string')
    return e.message;
  return 'The request could not be completed.';
}

export function revertMessage(abi: unknown[], data: unknown, fallback: string): string {
  if (typeof data === 'string') {
    try {
      const errors = (abi as JsonFragment[]).filter((e) => e.type === 'error');
      const parsed = new Interface(errors).parseError(data);
      if (parsed)
        return 'Reverted · ' + parsed.name + '(' + parsed.args.map(String).join(', ') + ')';
    } catch {
      /* A contract may revert with non-ABI data. */
    }
  }
  return fallback;
}

interface BlockAnchor {
  blockNumber: number;
  blockHash: string;
}

export async function checkWalletChain(
  wallet: Wallet,
  target: Pick<ContractTarget, 'chainId' | 'genesisHash'>,
  anchor?: BlockAnchor,
) {
  const chain = await wallet.request({ method: 'eth_chainId' });
  if (typeof chain !== 'string' || Number(chain) !== target.chainId)
    throw new Error('Switch your wallet to chain ID ' + target.chainId + '.');
  const genesis = (await wallet.request({
    method: 'eth_getBlockByNumber',
    params: ['0x0', false],
  })) as { hash?: string } | null;
  if (genesis?.hash?.toLowerCase() !== target.genesisHash.toLowerCase())
    throw new Error('The wallet network has a different genesis block.');
  if (anchor) {
    const block = (await wallet.request({
      method: 'eth_getBlockByNumber',
      params: [toQuantity(anchor.blockNumber), false],
    })) as { number?: string; hash?: string } | null;
    if (!block)
      throw new Error(
        'Your wallet has not indexed block ' + anchor.blockNumber + ' yet. Retry after it syncs.',
      );
    if (
      Number(block.number) !== anchor.blockNumber ||
      block.hash?.toLowerCase() !== anchor.blockHash.toLowerCase()
    )
      throw new Error(
        'Your wallet and the explorer disagree at block ' +
          anchor.blockNumber +
          '. Check the wallet RPC network and retry.',
      );
  }
}

export async function checkInterface(target: ContractTarget, signal: AbortSignal) {
  const res = await fetch(
    '/address/' + target.address + '/contract-interface?proxy=' + target.proxy,
    { cache: 'no-store', signal },
  );
  if (!res.ok)
    throw new Error(
      'Unable to confirm the current contract interface. Refresh the page before writing.',
    );
  const current: ContractTarget & BlockAnchor = await res.json();
  if (
    current.address?.toLowerCase() !== target.address.toLowerCase() ||
    current.abiAddress?.toLowerCase() !== target.abiAddress.toLowerCase() ||
    current.codeHash?.toLowerCase() !== target.codeHash.toLowerCase() ||
    current.genesisHash?.toLowerCase() !== target.genesisHash.toLowerCase() ||
    current.chainId !== target.chainId
  ) {
    throw new Error('The contract interface has changed. Refresh the page before writing.');
  }
  if (
    !Number.isSafeInteger(current.blockNumber) ||
    current.blockNumber < 0 ||
    !/^0x[\da-f]{64}$/i.test(current.blockHash)
  )
    throw new Error('The explorer could not confirm the current block. Retry before writing.');
  return { blockNumber: current.blockNumber, blockHash: current.blockHash };
}
