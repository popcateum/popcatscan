import type { PageServerLoad } from './$types';
import { clean, lookup } from '#lib/more/services/load.ts';
import type { Listing, Activity } from '#lib/more/services/types.ts';
export const load: PageServerLoad = async ({ url, fetch }) => {
  const q = clean(url, [
    'kind',
    'from',
    'to',
    'token',
    'method',
    'minBlock',
    'maxBlock',
    'after',
    'before',
    'min',
    'max',
    'status',
  ]);
  const params = Object.fromEntries(q);
  const path = url.pathname + url.search;
  for (const key of ['after', 'before']) {
    const value = q.get(key);
    if (!value) continue;
    const date = new Date(value + 'T00:00:00Z');
    if (
      !/^\d{4}-\d{2}-\d{2}$/.test(value) ||
      !Number.isFinite(date.getTime()) ||
      date.toISOString().slice(0, 10) !== value
    )
      return { result: null, error: 'Enter a valid UTC date.', params, path };
    q.set(key, String(date.getTime() / 1000 + (key === 'before' ? 86399 : 0)));
  }
  return { ...(await lookup<Listing<Activity>>(fetch, 'advanced-filter', q)), params, path };
};
