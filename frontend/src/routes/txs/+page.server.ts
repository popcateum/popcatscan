import type { PageServerLoad } from './$types';
import type { PageResult, Tx } from '#lib/types.ts';
import { api } from '#lib/server/api.ts';
import { pns } from '#lib/server/pns.ts';
import { listQuery, type ListSummary } from '#lib/detail/listing.ts';

export const load: PageServerLoad = async ({ fetch, url, parent }) => {
  const [result, summary] = await Promise.all([
    api<PageResult<Tx>>(fetch, '/transactions?' + listQuery(url)),
    api<ListSummary>(fetch, '/resources/network-summary').catch(() => null),
  ]);
  return { result, summary, pnsNames: pns.names((await parent()).overview, result.items) };
};
