import { matchesSystem, systemAddress, systemSearch } from '#lib/protocol-address.ts';
import { isHttpError, redirect } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import { pns } from '#lib/server/pns.ts';
import { isPnsQuery, supportsPns } from '#lib/pns.ts';
import type { Asset } from '#lib/assets/types.ts';
import type { PageResult } from '#lib/types.ts';

const resultPath =
  /^\/(block\/(?:[0-9]+|0x[0-9a-f]{64})|tx\/0x[0-9a-f]{64}|(?:address|token)\/0x[0-9a-f]{40})$/i;
const filters = ['all', 'block', 'tx', 'address', 'token'];
export const load: PageServerLoad = async ({ fetch, url, parent }) => {
  const query = (url.searchParams.get('q') ?? '').trim();
  const requested = url.searchParams.get('type') ?? 'all';
  const type = filters.includes(requested) ? requested : 'all';
  const address = /^0x[0-9a-f]{40}$/i.test(query);
  const hash = /^0x[0-9a-f]{64}$/i.test(query);
  const number = /^\d+$/.test(query);
  const system = matchesSystem(query)
    ? systemSearch(query, type, (await parent()).overview?.chainId)
    : null;
  if (system && query.toLowerCase() === systemAddress) redirect(303, system.href);
  const assets: Asset[] = [];
  const network = (type === 'all' || type === 'address') && isPnsQuery(query)
    ? (await parent()).overview : null;
  if (supportsPns(network)) {
    const result = await pns.lookup(network, query);
    if ('address' in result) redirect(303, '/address/' + result.address.toLowerCase());
    return { query, type, assets, system, pnsIssue: result.issue };
  }
  if (query && query.length <= 100) {
    let path: string | undefined;
    try {
      if (type === 'all' && (address || hash || number)) {
        try {
          path = (await api<{ path: string }>(fetch, '/search?q=' + encodeURIComponent(query)))
            .path;
        } catch (err) {
          if (!address || !isHttpError(err) || err.status !== 404) throw err;
          // An address may hold native currency without any indexed transfers.
          // Keep the token tracker shortcut when its contract can be identified.
          try {
            await api(fetch, '/token/' + query.toLowerCase());
            path = '/token/' + query.toLowerCase();
          } catch (lookup) {
            if (!isHttpError(lookup) || ![404, 503].includes(lookup.status)) throw lookup;
            path = '/address/' + query.toLowerCase();
          }
        }
      } else if (
        ((type === 'address' || type === 'token') && address) ||
        (type === 'block' && (number || hash)) ||
        (type === 'tx' && hash)
      ) {
        path = '/' + type + '/' + query.toLowerCase();
        await api(fetch, path);
      } else if (type === 'token' || type === 'all') {
        const q = '?pageSize=12&q=' + encodeURIComponent(query);
        const [tokens, nfts] = await Promise.all([
          api<PageResult<Asset>>(fetch, '/tokens' + q),
          api<PageResult<Asset>>(fetch, '/nfts' + q),
        ]);
        assets.push(...tokens.items, ...nfts.items);
      }
    } catch (err) {
      if (!isHttpError(err) || (err.status !== 404 && err.status !== 400)) throw err;
      path = undefined;
    }
    if (path && resultPath.test(path)) redirect(303, path);
  }
  return { query, type, assets, system };
};
