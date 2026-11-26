import type { PageResult } from '#lib/types.ts';
export type Listing<T> = PageResult<T>;
export type SignatureRecord = {
  id: number;
  signer: string;
  message: string;
  timestamp: number;
  signature: string;
};
export type Message = {
  hash: string;
  block: number;
  from: string;
  to: string;
  message: string;
  timestamp: number;
};
export type Activity = {
  hash: string;
  block: number;
  kind: string;
  from: string;
  to: string | null;
  amount: string;
  decimals: number | null;
  token: string | null;
  symbol: string | null;
  tokenId: string | null;
  status: boolean | null;
  method: string | null;
  timestamp: number;
};
export type Approval = {
  token: string;
  spender: string;
  kind: 'operator' | 'allowance' | 'token';
  idHex: string | null;
  standard: string;
  symbol: string | null;
  decimals: number | null;
  txHash: string;
  block: number;
  timestamp: number;
  value: string | null;
};
export type ApprovalPage = Listing<Approval> & {
  pending: number;
  chainId: number;
  blockNumber: number;
  blockHash: string;
  genesisHash: string;
};
