import type { PageServerLoad } from './$types';
import type { Block, PageResult, Tx } from '#lib/types.ts';
import { api } from '#lib/server/api.ts';
import { pageOf } from '#lib/detail/format.ts';

export const load: PageServerLoad = async ({ fetch, params, url }) => {
  const path = '/block/' + encodeURIComponent(params.id);
  const tab =
    url.searchParams.get('tab') === 'transactions' || url.searchParams.has('page')
      ? 'transactions'
      : 'overview';
  const [block, transactions] = await Promise.all([
    api<Block & { protocols: string[]; previousBlock: number | null; nextBlock: number | null }>(
      fetch,
      path,
    ),
    api<PageResult<Tx>>(fetch, path + '/transactions?page=' + pageOf(url)),
  ]);
  return { block, transactions, tab };
};
