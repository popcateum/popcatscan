import { json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { api } from '#lib/server/api.ts';
import type { Asset } from '#lib/assets/types.ts';
import type { PageResult } from '#lib/types.ts';
import { nameOf } from '#lib/assets/format.ts';

export const GET: RequestHandler = async ({ url, fetch }) => {
  const term = url.searchParams.get('q')?.trim() ?? '';
  if (term.length < 2 || term.length > 100) return json([]);
  const query = new URLSearchParams({ q: term, pageSize: '3' });
  const pages = await Promise.all(
    ['/tokens', '/nfts'].map((path) =>
      api<PageResult<Asset>>(fetch, path + '?' + query).catch(() => null),
    ),
  );
  return json(
    pages.flatMap((result) =>
      (result?.items ?? []).map((asset) => ({
        name: nameOf(asset),
        detail: [asset.standard, asset.symbol].filter(Boolean).join(' · '),
        href: '/token/' + asset.address,
        logo: asset.hasLogo ? '/token/' + asset.address + '/logo' : undefined,
      })),
    ),
  );
};
