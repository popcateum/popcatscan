import type { PageResult } from '#lib/types.ts';
import type { Asset, Catalog, Filters, Stream, Trade, Transfer } from '#lib/assets/types.ts';
import { api } from '#lib/server/api.ts';
import { pns } from '#lib/server/pns.ts';
import type { PnsNetwork } from '#lib/pns.ts';
import { pageOf } from '#lib/detail/format.ts';
import { listingSize } from '#lib/detail/listing.ts';

type Context = { fetch: typeof fetch; url: URL };
const rankPaths = { tokens: '/tokens', collections: '/nfts', topMints: '/nfts/top-mints' };
const transferPaths = {
  tokens: '/token-transfers',
  nfts: '/nfts/transfers',
  mints: '/nfts/mints',
  trades: '/nfts/trades',
};

function filtersFrom(url: URL): Filters {
  const value = (key: string) => url.searchParams.get(key)?.trim() || '';
  return {
    q: value('q'),
    days: value('days'),
    standard: value('standard'),
    contract: value('contract'),
    address: value('address'),
    tokenId: value('tokenId'),
    tx: value('tx'),
  };
}

function queryFor(filters: Filters, keys: (keyof Filters)[]) {
  const params = new URLSearchParams();
  for (const key of keys) {
    if (filters[key]) params.set(key, filters[key]);
  }
  return params;
}

function pathWith(path: string, query: URLSearchParams) {
  return path + (query.size ? '?' + query : '');
}

export async function loadCatalog(ctx: Context, kind: Catalog) {
  const filters = filtersFrom(ctx.url);
  const query = queryFor(filters, kind === 'tokens' ? ['q', 'days'] : ['q', 'days', 'standard']);
  if (listingSize(ctx.url) !== 25) query.set('pageSize', String(listingSize(ctx.url)));
  const path = pathWith(ctx.url.pathname, query);
  query.set('page', String(pageOf(ctx.url)));
  const result = await api<PageResult<Asset>>(ctx.fetch, pathWith(rankPaths[kind], query));
  return { kind, filters, path, result };
}

export async function loadStream(
  ctx: Context & { parent: () => Promise<{ overview: PnsNetwork }> },
  kind: Stream,
  contract?: string,
) {
  const filters = filtersFrom(ctx.url);
  if (contract) filters.contract = contract;
  const query = queryFor(filters, [
    'contract',
    'address',
    'tx',
    'days',
    ...(kind === 'tokens' ? [] : ['tokenId' as const]),
  ]);
  if (!contract && listingSize(ctx.url) !== 25) query.set('pageSize', String(listingSize(ctx.url)));
  const pageParams = new URLSearchParams(query);
  if (contract) {
    pageParams.delete('contract');
    pageParams.set('tab', 'transfers');
  }
  const path = pathWith(ctx.url.pathname, pageParams);
  if (kind === 'tokens') query.set('standard', 'ERC-20');
  query.set('page', String(pageOf(ctx.url)));
  const endpoint = pathWith(transferPaths[kind], query);
  if (kind === 'trades') {
    const trades = await api<PageResult<Trade>>(ctx.fetch, endpoint);
    return { kind, filters, path, trades, transfers: null };
  }
  const transfers = await api<PageResult<Transfer>>(ctx.fetch, endpoint);
  const pnsNames = pns.names((await ctx.parent()).overview, transfers.items);
  return { kind, filters, path, transfers, trades: null, pnsNames };
}
