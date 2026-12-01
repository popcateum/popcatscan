import { api } from '#lib/server/api.ts';
import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
export const load: PageServerLoad = async ({ url, setHeaders, fetch }) => {
  setHeaders({ 'cache-control': 'private, no-store', 'referrer-policy': 'no-referrer' });
  const p = url.searchParams;
  const kind = p.get('kind') ?? '',
    address = (p.get('address') ?? '').toLowerCase(),
    tokenId = p.get('tokenId') ?? '';
  if (p.get('view') === 'mine' || !p.size)
    return { mine: true, kind, address, tokenId, caseId: '', category: '', policy: null };
  if (
    !['nft', 'collection', 'token', 'contract'].includes(kind) ||
    !/^0x[0-9a-f]{40}$/.test(address) ||
    (kind === 'nft' ? !/^\d{1,78}$/.test(tokenId) || BigInt(tokenId) >= 2n ** 256n : !!tokenId)
  )
    error(400, 'Invalid report target');
  return {
    mine: false,
    policy: await api<{ reportsEnabled: boolean; reportCategories: string[] }>(
      fetch,
      '/report-policy',
    ),
    kind,
    address,
    tokenId,
    caseId: p.get('case') ?? '',
    category: p.get('category') ?? '',
  };
};
