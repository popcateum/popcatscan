import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import { listQuery } from '#lib/detail/listing.ts';
import { hasSearch, views, type BlockchainPage } from '#lib/blockchain/views.ts';

export const load: PageServerLoad = async ({ params, url, fetch }) => {
  const view = views[params.view];
  const query = listQuery(url);
  const q = hasSearch(view.kind) ? url.searchParams.get('q')?.trim() || '' : '';
  if (q) query.set('q', q);
  const block = view.kind === 'internal' ? url.searchParams.get('block')?.trim() || '' : '';
  if (block) {
    if (!/^\d+$/.test(block) || !Number.isSafeInteger(Number(block))) {
      error(400, 'Enter a nonnegative block number.');
    }
    query.set('block', block);
  }
  const result = await api<BlockchainPage>(fetch, '/blockchain/' + view.kind + '?' + query);
  return { slug: params.view, result, block, q, path: url.pathname + url.search };
};
