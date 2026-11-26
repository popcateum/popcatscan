export interface NftItem {
  address: string;
  id: string;
  collection: string | null;
  standard: 'ERC-721' | 'ERC-1155';
  recipient: string;
  lastTransfer: string;
  lastBlock: number;
  live: boolean;
  uri: string | null;
  hasImage: boolean;
  metadata: { name: string | null; description: string | null; attributes: { name: string; value: string }[] } | null;
  updatedAt: number | null;
  checkedAt: number | null;
  refreshing: boolean;
  refreshLimited?: boolean;
  error: string | null;
}
