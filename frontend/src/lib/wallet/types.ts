import type { Standard, TokenMetadata, Transfer } from '#lib/assets/types.ts';
import type { BlockchainPage } from '#lib/blockchain/views.ts';
import type { ContractWorkspaceData } from '#lib/detail/contract-views.ts';
import type { AddressInfo, Block, NativeTransfer, PageResult, Tx } from '#lib/types.ts';

export const walletTabs = [
  'native',
  'transactions',
  'internal',
  'erc20',
  'erc721',
  'erc1155',
  'mined',
  'analytics',
  'assets',
  'contract',
] as const;
export type WalletTab = (typeof walletTabs)[number];
export const directions = ['all', 'in', 'out', 'self'] as const;
export type Direction = (typeof directions)[number];

export interface Holding extends TokenMetadata {
  contractAddress: string;
  decimals: number | null;
  tokenId: string | null;
  amount: string;
}

type TransactionReference = Pick<
  Tx,
  'hash' | 'blockNumber' | 'timestamp' | 'from' | 'to' | 'value'
>;

export interface WalletProfile extends AddressInfo {
  checksumAddress?: string;
  chainId: number;
  chainName: string;
  dataMode: string;
  blockNumber: number | null;
  balanceWei: string | null;
  nonce: string | null;
  accountType: 'address' | 'delegated' | 'contract' | null;
  firstSent: TransactionReference | null;
  latestSent: TransactionReference | null;
  fundedBy: TransactionReference | null;
  contractCreator?: { deployer: string; txHash: string; timestamp: number } | null;
  tokenTracker?: TokenMetadata | null;
  holdings: Holding[];
  fromGenesis: boolean;
  holdingsComplete: boolean;
}

export interface WalletAnalytics {
  sentCount: number;
  receivedCount: number;
  selfCount: number;
  failedCount: number;
  sentValue: string;
  receivedValue: string;
  feesPaid: string | null;
  history: { date: string; sent: number; received: number }[];
}

export type Activity =
  | { kind: 'native'; result: PageResult<NativeTransfer> }
  | { kind: 'transactions'; result: PageResult<Tx> }
  | { kind: 'transfers'; standard: Standard; result: PageResult<Transfer> }
  | { kind: 'mined'; result: PageResult<Block> }
  | { kind: 'internal'; result: BlockchainPage }
  | { kind: 'analytics'; stats: WalletAnalytics }
  | { kind: 'assets' }
  | { kind: 'contract'; workspace: ContractWorkspaceData }
  | { kind: 'error'; message: string };
