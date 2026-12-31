import { matchesSystem, systemMatch, systemPath } from '#lib/protocol-address.ts';
import { json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { api } from '#lib/server/api.ts';
import type { Asset } from '#lib/assets/types.ts';
import type { AddressInfo, Overview, PageResult } from '#lib/types.ts';
import { isPnsQuery, pnsName, supportsPns } from '#lib/pns.ts';
import { pns } from '#lib/server/pns.ts';
import { nameOf } from '#lib/assets/format.ts';

export const GET: RequestHandler = async ({ url, fetch }) => {
  const term = url.searchParams.get('q')?.trim() ?? '';
  const network = isPnsQuery(term) && url.searchParams.get('type') !== 'token'
    ? await api<Overview>(fetch, '/overview').catch(() => null) : null;
  if (supportsPns(network)) {
    if (!pnsName(term)) return json([]);
    const result = await pns.lookup(network, term);
    return json('address' in result ? [{
      name: result.name,
      detail: 'PNS · ' + result.address,
      href: '/address/' + result.address.toLowerCase(),
      pns: true,
    }] : [], { headers: { 'cache-control': 'no-store' } });
  }
  if (term.length < 2 || term.length > 100) return json([]);
  // The API labels this address only on Popcateum mainnet.
  const account = matchesSystem(term) ? api<AddressInfo>(fetch, systemPath).catch(() => null) : null;
  const query = new URLSearchParams({ q: term, pageSize: '3' });
  const [address, ...pages] = await Promise.all([
    account,
    ...['/tokens', '/nfts'].map((path) =>
      api<PageResult<Asset>>(fetch, path + '?' + query).catch(() => null),
    ),
  ]);
  return json([
    ...(address?.systemLabel ? [systemMatch] : []),
    ...pages.flatMap((result) =>
      (result?.items ?? []).map((asset) => ({
        name: nameOf(asset),
        detail: [asset.standard, asset.symbol].filter(Boolean).join(' · '),
        href: '/token/' + asset.address,
        logo: asset.hasLogo ? '/token/' + asset.address + '/logo' : undefined,
      })),
    ),
  ]);
};
