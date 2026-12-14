import { adminOp } from '#lib/server/admin.ts';
import { pageOf } from '#lib/detail/format.ts';
import type { IndexedTokens } from '#lib/admin/token-images.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
  const search = event.url.searchParams.get('search')?.trim() ?? '';
  const selected = event.url.searchParams.get('kind');
  const kind = selected === 'ft' || selected === 'nft' ? selected : 'all';
  const tokens = await adminOp<IndexedTokens>(event, 'list_indexed_tokens', {
    search,
    kind,
    page: pageOf(event.url),
  });
  return { ...tokens, search, kind };
};
