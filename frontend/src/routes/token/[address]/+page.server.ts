import { systemAddress, systemPath } from '#lib/protocol-address.ts';
import { redirect } from '@sveltejs/kit';
import { reportNotices } from '#lib/server/report-notices.ts';
import type { PageServerLoad } from './$types';
import type { Asset, TokenProfile } from '#lib/assets/types.ts';
import { loadContractCode } from '#lib/server/contract-code.ts';
import type { PageResult } from '#lib/types.ts';
import { api } from '#lib/server/api.ts';
import { loadStream } from '#lib/server/assets/load.ts';
import { pageOf } from '#lib/detail/format.ts';

export const load: PageServerLoad = async (event) => {
  if (event.params.address.toLowerCase() === systemAddress && (await event.parent()).overview?.chainId === 1213) {
    const page = pageOf(event.url);
    redirect(302, systemPath + (page > 1 ? '?tab=native&page=' + page : ''));
  }
  const path = '/token/' + encodeURIComponent(event.params.address.toLowerCase());
  const [asset, profile] = await Promise.all([
    api<Asset>(event.fetch, path), api<TokenProfile | null>(event.fetch, path + '/profile').catch(() => null)
  ]);
  const notices = await reportNotices(event.fetch, asset.standard === 'ERC-20' ? 'token':'collection', asset.address);
  const query = event.url.searchParams;
  const section = query.get('tab');
  if (section === 'contract' || section === 'code') {
    return { notices, asset, profile, path, tab: 'contract' as const, workspace: await loadContractCode(event.fetch, asset.address, query.get('view')) };
  }
  // Existing links to a transfer page or a filtered transfer list keep their original meaning.
  const transferQuery = ['page', 'address', 'tx', 'days', 'tokenId'].some((key) => query.has(key));
  if (section === 'holders' || (!section && asset.standard === 'ERC-20' && !transferQuery)) {
    const holders = await api<PageResult<{ address: string; quantity: string }>>(
      event.fetch,
      path + '/holders?page=' + pageOf(event.url),
    );
    return { notices, asset, profile, path, tab: 'holders' as const, holders };
  }
  const activity = await loadStream(
    event,
    asset.standard === 'ERC-20' ? 'tokens' : 'nfts',
    asset.address,
  );
  return { notices, asset, profile, path, tab: 'transfers' as const, activity, pnsNames: activity.pnsNames };
};
