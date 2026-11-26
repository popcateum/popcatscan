import type { PageServerLoad } from './$types';
import type { Block, PageResult } from '#lib/types.ts';
import { api } from '#lib/server/api.ts';
import { listQuery, type ListSummary } from '#lib/detail/listing.ts';

interface IndexingStatus {
  backfill: {
    from: number;
    indexedThrough: number | null;
    remainingBlocks: number;
  } | null;
}

export const load: PageServerLoad = async ({ fetch, url, depends }) => {
  depends('explorer:overview');
  const [result, status, summary] = await Promise.all([
    api<PageResult<Block>>(fetch, '/blocks?' + listQuery(url)),
    api<IndexingStatus>(fetch, '/indexing').catch(() => null),
    api<ListSummary>(fetch, '/resources/network-summary').catch(() => null),
  ]);
  return { result, summary, backfill: status?.backfill };
};
