export type Standard = 'ERC-20' | 'ERC-721' | 'ERC-1155';
export type Catalog = 'tokens' | 'collections' | 'topMints';
export type Stream = 'tokens' | 'nfts' | 'mints' | 'trades';

export interface TokenMetadata {
  hasLogo?: boolean;
  standard: Standard;
  name: string | null;
  symbol: string | null;
}

export interface TokenProfile {
  address: string;
  website: string | null;
  description: string | null;
  logoUrl: string | null;
}

export interface Asset extends TokenMetadata {
  address: string;
  decimals: number | null;
  transferCount: number;
  mintCount: number;
  holderCount: number;
  itemCount: number;
  saleCount: number;
  lastTransferBlock: number | null;
  rank: number | null;
  indexed: boolean;
  totalSupply: string | null;
  holdersOverview?: HoldersAnalytics | null;
  verifiedContract?: boolean;
}

export interface HoldersAnalytics {
  totalQuantity: string;
  completeHistory: boolean;
  gini: number | null;
  onePercentHolders: number;
  cohorts: { maxRank: number | null; holders: number; quantity: string }[];
  tiers: { minExclusive: number; holders: number; quantity: string }[] | null;
  depth: { minExclusive: number; holders: number }[] | null;
}

export interface Transfer extends TokenMetadata {
  hash: string;
  blockNumber: number;
  timestamp: number;
  logIndex: number;
  batchIndex: number;
  contractAddress: string;
  decimals: number | null;
  from: string;
  to: string;
  tokenId: string | null;
  amount: string;
}

export interface Trade extends TokenMetadata {
  hash: string;
  blockNumber: number;
  timestamp: number;
  logIndex: number;
  marketplace: string;
  contractAddress: string;
  tokenId: string;
  amount: string;
  seller: string;
  buyer: string;
  paymentToken: string | null;
  paymentAmount: string;
  paymentSymbol: string | null;
  paymentDecimals: number | null;
}

export interface FlowEdge {
  from: string;
  to: string;
  amount: string;
  transferCount: number;
}
export interface Flow {
  days: number | null;
  edges: FlowEdge[];
}

export interface Filters {
  q: string;
  days: string;
  standard: string;
  contract: string;
  address: string;
  tokenId: string;
  tx: string;
}
