import type { PageServerLoad } from './$types';
import { lookup } from '#lib/server/more-contracts.ts';
type Hit = {
  name: string;
  address: string;
  file: string;
  compiler: string;
  block: number;
  excerpt: string | null;
  deployer: string | null;
  creationBlock: number | null;
};
export const load: PageServerLoad = async ({ fetch, url }) => {
  const params = new URLSearchParams();
  for (const key of [
    'q',
    'address',
    'compiler',
    'minBlock',
    'maxBlock',
    'deployer',
    'fromDate',
    'toDate',
    'page',
  ]) {
    const value = url.searchParams.get(key)?.trim();
    if (value) params.set(key, value);
  }
  const fields = Object.fromEntries(params);
  if (!url.search) return { fields, result: null, issue: '' };
  for (const [key, out] of [
    ['fromDate', 'fromTime'],
    ['toDate', 'toTime'],
  ]) {
    if (!params.has(key)) continue;
    const text = params.get(key)!;
    const date = new Date(text + 'T00:00:00Z');
    if (
      !/^\d{4}-\d{2}-\d{2}$/.test(text) ||
      !Number.isFinite(date.getTime()) ||
      date.toISOString().slice(0, 10) !== text
    )
      return { fields, result: null, issue: 'Enter a valid UTC date.' };
    params.set(out, String(date.getTime() / 1000 + (key === 'toDate' ? 86400 : 0)));
    params.delete(key);
  }
  return {
    fields,
    ...(await lookup<{ items: Hit[]; page: number; hasMore: boolean }>(
      fetch,
      '/contract-tools/search?' + params,
    )),
  };
};
