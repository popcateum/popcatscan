export interface Ranking {
  address: string;
  count: number;
  value: string;
}
export interface ActivityDay {
  date: string;
  blocks: number;
  transactions: number;
  tokenTransfers: number;
  nftTransfers: number;
  gasUsed: string;
}
export interface Statistics {
  days: number;
  startTimestamp: number | null;
  endTimestamp: number | null;
  totalBlocks: number;
  totalTransactions: number;
  activeSenders: number;
  activeRecipients: number;
  gasUsed: string;
  senders: Ranking[];
  receivers: Ranking[];
  producers: Ranking[];
  contracts: Ranking[];
  history: ActivityDay[];
}
export const boards = [
  {
    key: 'senders',
    title: 'Top Senders',
    countLabel: 'Transactions sent',
    valueLabel: 'Native value sent',
  },
  {
    key: 'receivers',
    title: 'Top Recipients',
    countLabel: 'Transactions received',
    valueLabel: 'Native value received',
  },
  {
    key: 'producers',
    title: 'Block Producers',
    countLabel: 'Blocks produced',
    valueLabel: 'Gas used',
  },
  {
    key: 'contracts',
    title: 'Token Contracts',
    countLabel: 'Transactions received',
    valueLabel: 'Native value received',
  },
] as const;
export type Board = (typeof boards)[number];
export const dayOptions = [1, 7, 14, 30] as const;
export const rankingDays = [1, 3, 7, 14, 30] as const;
export const rankingSections = ['Overview', 'Transactions', 'Tokens', 'Network'] as const;
export type RankingSection = (typeof rankingSections)[number];
export function daysParam(url: URL, fallback: number, allowed: readonly number[] = dayOptions) {
  const days = Number(url.searchParams.get('days'));
  return allowed.some((d) => d === days) ? days : fallback;
}
export function dayLabel(day: string) {
  return new Intl.DateTimeFormat('en-US', { dateStyle: 'long', timeZone: 'UTC' }).format(
    new Date(day + 'T00:00:00Z'),
  );
}
export function indexedPeriod(s: Statistics) {
  const format = (ts: number) => new Date(ts * 1000).toISOString().slice(0, 16).replace('T', ' ');
  if (s.startTimestamp == null || s.endTimestamp == null) return 'Waiting for indexed blocks.';
  return format(s.startTimestamp) + ' – ' + format(s.endTimestamp) + ' UTC';
}
