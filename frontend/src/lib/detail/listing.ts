import { pageOf } from './format';

export const rowCounts = [10, 25, 50, 100];

export function listingSize(url: URL) {
  const n = Number(url.searchParams.get('pageSize') ?? url.searchParams.get('ps'));
  return rowCounts.includes(n) ? n : 25;
}

export function listQuery(url: URL) {
  return new URLSearchParams({ page: String(pageOf(url)), pageSize: String(listingSize(url)) });
}

export interface ListSummary {
  height: number | null;
  blocks: number;
  utilization: number | null;
  burntFeesWei: string | null;
  transactions: number;
  feesWei: string | null;
  avgFeeWei: string | null;
}
