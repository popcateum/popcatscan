import { reportNotices } from '#lib/server/report-notices.ts';
import { fail } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';
import type { PageServerLoad, Actions } from './$types';
import { api } from '#lib/server/api.ts';
import type { NftItem } from '#lib/assets/nft.ts';

function path(params: { address: string; id: string }) {
  return '/nft/' + encodeURIComponent(params.address) + '/' + encodeURIComponent(params.id);
}

export const load: PageServerLoad = async ({ fetch, params, depends }) => {
  depends('explorer:nft-item');
  const [item, notices] = await Promise.all([api<NftItem>(fetch,path(params)),reportNotices(fetch,'nft',params.address,params.id)]);
  return {item, notices};
};

export const actions: Actions = {
  default: async ({ fetch, params }) => {
    try {
      const response = await fetch(API_BASE_URL.replace(/\/$/, '') + path(params) + '/metadata', {
        method: 'POST', signal: AbortSignal.timeout(55_000),
      });
      if (!response.ok) return fail(503, { notice: 'Metadata refresh is unavailable. Try again shortly.' });
      const item: NftItem = await response.json();
      if (item.refreshing) return { notice: 'A metadata refresh is already in progress.' };
      if (item.refreshLimited) return { notice: 'Metadata was checked recently. Try again in 15 seconds.' };
      return { notice: item.error ?? 'Metadata checked.' };
    } catch {
      return fail(503, { notice: 'The metadata refresh request could not be completed.' });
    }
  },
};
