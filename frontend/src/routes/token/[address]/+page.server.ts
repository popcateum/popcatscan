import { isHttpError } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import type { Asset } from '#lib/assets/types.ts';
import type { VerifiedContract } from '#lib/blockchain/views.ts';
import type { PageResult } from '#lib/types.ts';
import { api } from '#lib/server/api.ts';
import { loadStream } from '#lib/server/assets/load.ts';
import { pageOf } from '#lib/detail/format.ts';

export const load: PageServerLoad = async (event) => {
  const asset = await api<Asset>(event.fetch, '/token/' + encodeURIComponent(event.params.address));
  const path = '/token/' + asset.address;
  const query = event.url.searchParams;
  const section = query.get('tab');
  if (section === 'contract' || section === 'code') {
    let contract: VerifiedContract | null = null;
    try {
      contract = await api<VerifiedContract>(event.fetch, '/blockchain/verified/' + asset.address);
    } catch (err) {
      if (!isHttpError(err, 404)) throw err;
    }
    return { asset, path, tab: 'contract' as const, contract };
  }
  // Existing links to a transfer page or a filtered transfer list keep their original meaning.
  const transferQuery = ['page', 'address', 'tx', 'days', 'tokenId'].some((key) => query.has(key));
  if (section === 'holders' || (!section && asset.standard === 'ERC-20' && !transferQuery)) {
    const holders = await api<PageResult<{ address: string; quantity: string }>>(
      event.fetch,
      path + '/holders?page=' + pageOf(event.url),
    );
    return { asset, path, tab: 'holders' as const, holders };
  }
  const activity = await loadStream(
    event,
    asset.standard === 'ERC-20' ? 'tokens' : 'nfts',
    asset.address,
  );
  return { asset, path, tab: 'transfers' as const, activity };
};
