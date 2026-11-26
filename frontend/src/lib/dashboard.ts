export const feedCookie = 'popcatscan-home-feeds';
export const feedNames = {
  blocks: 'Latest Blocks',
  txs: 'Latest Transactions',
  transfers: 'Latest Token Transfers',
  mints: 'Latest NFT Mints',
} as const;
export type FeedKind = keyof typeof feedNames;
export function feedKind(value: unknown): value is FeedKind {
  return typeof value === 'string' && Object.hasOwn(feedNames, value);
}
export function feedPair(raw: string | undefined): [FeedKind, FeedKind] {
  const [left, right] = raw?.split(',') ?? [];
  return feedKind(left) && feedKind(right) && left !== right ? [left, right] : ['blocks', 'txs'];
}
