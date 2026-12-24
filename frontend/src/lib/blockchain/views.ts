import type { PageResult } from '#lib/types.ts';

export type Row = Record<string, string | number | boolean | null>;
export interface Implementation {
  address: string;
  verified: boolean;
  blockNumber: number;
  blockHash: string;
}
export interface BlockchainPage extends PageResult<Row> {
  status: 'ready' | 'partial' | 'unsupported' | 'unavailable' | 'unconfigured';
  note: string;
  fromBlock?: number | null;
  toBlock?: number | null;
}
export interface VerifiedContract {
  address: string;
  name: string;
  compiler: string;
  verifiedAt: number;
  blockNumber: number;
  blockIndexed?: boolean;
  blockHash?: string;
  codeHash: string;
  sourcePath: string;
  matchType: string;
  creationTxHash?: string | null;
  constructorArguments?: string | null;
  settings: Record<string, unknown>;
  immutableValues: unknown;
  sources: Record<string, string>;
}

type Display =
  | 'text'
  | 'number'
  | 'timestamp'
  | 'address'
  | 'hash'
  | 'tx'
  | 'block'
  | 'canonicalHash'
  | 'native'
  | 'gwei'
  | 'depositAmount'
  | 'success'
  | 'verified'
  | 'rank'
  | 'bridgeParty';

export interface Column {
  key: string;
  label: string;
  display: Display;
}

function column(key: string, label: string, display: Display = 'text'): Column {
  return { key, label, display };
}
const tx = column('txHash', 'Transaction Hash', 'tx');
const height = column('blockNumber', 'Block', 'block');
const time = column('timestamp', 'Block Time', 'timestamp');
const from = column('from', 'From', 'address');
const to = column('to', 'To', 'address');
const amount = column('value', 'Value', 'native');
const nonce = column('nonce', 'Nonce', 'number');
const success = column('success', 'Result', 'success');
const validatorAmount = column('amountGwei', 'Amount', 'depositAmount');

export const views = {
  txsPending: {
    kind: 'pending',
    title: 'Pending Transactions',
    singular: 'pending transaction',
    plural: 'pending transactions',
    columns: [
      column('hash', 'Transaction Hash', 'hash'),
      column('pool', 'Pool'),
      nonce,
      from,
      to,
      amount,
      column('gas', 'Gas Limit', 'number'),
      column('gasPrice', 'Gas Price', 'gwei'),
    ],
  },
  txsInternal: {
    kind: 'internal',
    title: 'Contract Internal Transactions',
    singular: 'internal call',
    plural: 'internal calls',
    columns: [
      column('hash', 'Parent Transaction Hash', 'tx'),
      height,
      column('type', 'Call Type'),
      column('traceAddress', 'Trace Path'),
      from,
      to,
      amount,
      success,
    ],
  },
  txCrossChain: {
    kind: 'cross-chain',
    title: 'Cross-Chain Transactions',
    singular: 'bridge event',
    plural: 'bridge events',
    columns: [
      tx,
      height,
      time,
      column('event', 'Bridge Event'),
      column('from', 'From', 'bridgeParty'),
      column('to', 'To', 'bridgeParty'),
      column('bridge', 'Local Bridge', 'address'),
      column('remoteChainId', 'Remote Chain ID', 'number'),
      column('localToken', 'Local Token', 'address'),
      column('remoteToken', 'Remote Token', 'hash'),
      column('amount', 'Amount (raw units)', 'number'),
    ],
  },
  txsBeaconDeposit: {
    kind: 'deposits',
    title: 'Beacon Deposits',
    singular: 'deposit',
    plural: 'deposits',
    columns: [
      column('index', 'Deposit Index', 'number'),
      tx,
      height,
      time,
      from,
      column('depositContract', 'Deposit Contract', 'address'),
      column('publicKey', 'Validator Public Key', 'hash'),
      column('withdrawalCredentials', 'Withdrawal Credentials', 'hash'),
      validatorAmount,
    ],
  },
  txsBuilderRequests: {
    kind: 'builder-requests',
    title: 'Builder Requests',
    singular: 'builder request',
    plural: 'builder requests',
    columns: [
      tx, height, time, column('event', 'Request'), column('from', 'Tx sender', 'address'),
      column('publicKey', 'Builder public key', 'hash'), validatorAmount,
      column('sourceAddress', 'Exit source', 'address'),
      column('withdrawalCredentials', 'Withdrawal credentials', 'hash'),
    ],
  },
  txsBeaconWithdrawal: {
    kind: 'withdrawals',
    title: 'Beacon Withdrawals',
    singular: 'withdrawal',
    plural: 'withdrawals',
    columns: [
      column('index', 'Withdrawal Index', 'number'),
      height,
      time,
      column('validatorIndex', 'Validator / Builder', 'number'),
      column('to', 'Recipient', 'address'),
      validatorAmount,
    ],
  },
  txsBlobs: {
    kind: 'blobs',
    title: 'Blobs',
    singular: 'blob',
    plural: 'blobs',
    columns: [
      column('hash', 'Versioned Hash', 'hash'),
      tx,
      height,
      time,
      column('index', 'Blob Index', 'number'),
      from,
      to,
    ],
  },
  txsAA: {
    kind: 'aa',
    title: 'AA Transactions',
    singular: 'user operation',
    plural: 'user operations',
    columns: [
      column('userOpHash', 'User Operation Hash', 'hash'),
      tx,
      height,
      time,
      column('sender', 'Sender', 'address'),
      column('bundler', 'Bundler', 'address'),
      column('entryPoint', 'EntryPoint', 'address'),
      column('paymaster', 'Paymaster', 'address'),
      nonce,
      success,
      column('actualGasCost', 'Gas Cost', 'native'),
      column('actualGasUsed', 'Gas Used', 'number'),
    ],
  },
  txnAuthList: {
    kind: 'authorizations',
    title: 'EIP-7702 Authorizations',
    singular: 'authorization',
    plural: 'authorizations',
    columns: [
      tx,
      height,
      time,
      column('index', 'Authorization Index', 'number'),
      column('authority', 'Authority', 'address'),
      column('delegate', 'Delegate', 'address'),
      column('chainId', 'Chain ID', 'number'),
      nonce,
    ],
  },
  blocks_forked: {
    kind: 'forks',
    title: 'Forked Blocks (Reorgs)',
    singular: 'forked block',
    plural: 'forked blocks',
    columns: [
      column('blockNumber', 'Height', 'block'),
      column('hash', 'Forked Block Hash', 'hash'),
      column('canonicalHash', 'Canonical Hash', 'canonicalHash'),
      time,
      column('observedAt', 'Reorg Observed', 'timestamp'),
      column('transactionCount', 'Transactions', 'number'),
      column('miner', 'Producer', 'address'),
      column('parentHash', 'Parent Hash', 'hash'),
    ],
  },
  uncles: {
    kind: 'uncles',
    title: 'Uncles',
    singular: 'uncle',
    plural: 'uncles',
    columns: [
      column('hash', 'Uncle Block Hash', 'hash'),
      column('uncleNumber', 'Uncle Height', 'number'),
      column('uncleTimestamp', 'Uncle Time', 'timestamp'),
      column('miner', 'Uncle Producer', 'address'),
      column('blockNumber', 'Inclusion Block', 'block'),
      column('timestamp', 'Inclusion Time', 'timestamp'),
      column('index', 'Uncle Index', 'number'),
    ],
  },
  accounts: {
    kind: 'accounts',
    title: 'Top Accounts',
    singular: 'account',
    plural: 'accounts',
    columns: [
      column('rank', 'Rank', 'rank'),
      column('address', 'Address', 'address'),
      column('balance', 'Balance', 'native'),
      column('blockNumber', 'Balance at Block', 'block'),
    ],
  },
  contractsVerified: {
    kind: 'verified',
    title: 'Verified Contracts',
    singular: 'verified contract',
    plural: 'verified contracts',
    columns: [
      column('address', 'Contract Address', 'address'),
      column('name', 'Contract Name', 'verified'),
      column('matchType', 'Match Type'),
      column('compiler', 'Compiler'),
      column('verifiedAt', 'Verified', 'timestamp'),
      column('blockNumber', 'Verification Block', 'block'),
      column('codeHash', 'Runtime Code Hash', 'hash'),
    ],
  },
} satisfies Record<
  string,
  {
    kind: string;
    title: string;
    singular: string;
    plural: string;
    columns: Column[];
  }
>;

export type BlockchainView = keyof typeof views;
export function isBlockchainView(slug: string): slug is BlockchainView {
  return Object.hasOwn(views, slug);
}

export function hasSearch(kind: string) {
  return !['pending', 'internal', 'accounts'].includes(kind);
}
