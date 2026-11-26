import type { PageServerLoad } from './$types';
import type { PageResult, Tx } from '#lib/types.ts';
import { api } from '#lib/server/api.ts';
import { listQuery, type ListSummary } from '#lib/detail/listing.ts';

export const load: PageServerLoad = async ({ fetch, url }) => {
  const [result, summary] = await Promise.all([
    api<PageResult<Tx>>(fetch, '/transactions?' + listQuery(url)),
    api<ListSummary>(fetch, '/resources/network-summary').catch(() => null),
  ]);
  return { result, summary };
};
