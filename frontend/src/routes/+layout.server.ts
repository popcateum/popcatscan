import type { LayoutServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import { etherQuote } from '#lib/server/market.ts';
import type { Overview } from '#lib/types.ts';
import { CHAIN_NAME } from '$app/env/private';

export const load: LayoutServerLoad = async ({ fetch, depends }) => {
  depends('explorer:overview');
  const overview = await api<Overview>(fetch, '/overview').catch(() => null);
  const market = overview?.chainId === 1 ? await etherQuote() : null;
  return {
    overview,
    market,
    chainName: overview?.chainName || CHAIN_NAME,
    now: Math.floor(Date.now() / 1000),
  };
};
