import { api } from './api';
import { error } from '@sveltejs/kit';
import type { ActivityDay, Statistics } from '#lib/resources/data.ts';
export function summary(d: ActivityDay) {
  const n = (v: number) => v.toLocaleString('en-US');
  return (
    n(d.blocks) +
    ' blocks, ' +
    n(d.transactions) +
    ' transactions, ' +
    n(d.tokenTransfers - d.nftTransfers) +
    ' ERC-20 transfers and ' +
    n(d.nftTransfers) +
    ' NFT transfers.'
  );
}
export async function digestArchive(fetcher: typeof fetch) {
  const s = await api<Statistics>(fetcher, '/resources/stats?days=30');
  const last =
    s.endTimestamp == null ? '' : new Date(s.endTimestamp * 1000).toISOString().slice(0, 10);
  // Both boundary days of a rolling window may be partial. Only publish complete UTC days.
  const first =
    s.startTimestamp == null ? '' : new Date(s.startTimestamp * 1000).toISOString().slice(0, 10);
  return {
    issues: s.history.filter((d) => d.blocks > 0 && d.date < last && d.date > first).reverse(),
    latest: s.history.find((d) => d.blocks > 0 && d.date === last) ?? null,
  };
}
export async function digestIssue(fetcher: typeof fetch, date: string) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) error(404, 'Issue not found');
  const start = Date.parse(date + 'T00:00:00Z') / 1000;
  if (
    !Number.isFinite(start) ||
    start < 0 ||
    new Date(start * 1000).toISOString().slice(0, 10) !== date
  )
    error(404, 'Issue not found');
  const end = start + 86399;
  const s = await api<Statistics>(fetcher, '/resources/stats?days=1&end=' + end);
  const issue = s.history.find((d) => d.date === date && d.blocks > 0);
  if (!issue) error(404, 'No blocks are indexed for this UTC day');
  return { issue, complete: (s.endTimestamp ?? 0) >= end };
}
