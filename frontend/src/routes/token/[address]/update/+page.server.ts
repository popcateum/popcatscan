import type { PageServerLoad } from './$types';
import type { Asset, TokenProfile } from '#lib/assets/types.ts';
import { api } from '#lib/server/api.ts';

export const load: PageServerLoad = async ({ fetch, params, url }) => {
  const path = '/token/' + encodeURIComponent(params.address);
  const request = url.searchParams.get('request');
  const [asset, profile, receipt] = await Promise.all([
    api<Asset>(fetch, path),
    api<TokenProfile | null>(fetch, path + '/profile'),
    request
      ? api<{ id: string; status: string; reason?: string }>(
          fetch,
          path + '/profile/submissions/' + encodeURIComponent(request),
        )
      : null,
  ]);
  return { asset, profile, receipt };
};
