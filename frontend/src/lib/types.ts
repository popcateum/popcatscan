export interface Block {
  number: number;
  hash: string;
  parentHash: string;
  timestamp: number;
  miner: string;
  gasUsed: number;
  gasLimit: number;
  slotNumber: number | null;
  blockAccessListHash: string | null;
  chargedGas: number | null;
  transactionCount: number;
  baseFeePerGas: string | null;
}
export interface Tx {
  hash: string;
  blockNumber: number;
  transactionIndex: number;
  from: string;
  to: string | null;
  contractAddress: string | null;
  contractTokenName: string | null;
  contractTokenSymbol: string | null;
  value: string;
  gasPrice: string | null;
  gas: number;
  status: boolean | null;
  gasUsed: number | null;
  timestamp: number;
  input: string;
}
export interface PageResult<T> {
  items: T[];
  page: number;
  pageSize: number;
  total: number;
}
export interface AddressInfo {
  systemLabel?: string | null;
  verifiedContract: boolean;
  tokenStandard?: string | null;
  address: string;
  transactionCount: number;
}
export interface Day {
  date: string;
  transactions: number;
}
export interface Overview {
  latestBlock: number | null;
  totalTransactions: number;
  totalBlocks: number;
  assetIndexedBlocks: number;
  chainId: number;
  chainName: string;
  dataMode: string;
  gasPriceGwei: string | null;
  history: Day[];
  latestBlocks: Block[];
  latestTransactions: Tx[];
}

export interface NativeTransfer {
  hash: string;
  blockNumber: number;
  logIndex: number;
  from: string;
  to: string;
  amount: string;
}
