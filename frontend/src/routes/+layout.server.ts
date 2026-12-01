import type { LayoutServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import { etherQuote } from '#lib/server/market.ts';
import type { Overview } from '#lib/types.ts';
import type { Branding } from '#lib/network.ts';
import { CHAIN_NAME } from '$app/env/private';

export const load: LayoutServerLoad = async ({ fetch, depends }) => {
  depends('explorer:overview');
  const [overview, branding] = await Promise.all([
    api<Overview>(fetch, '/overview').catch(() => null),
    api<Branding>(fetch, '/branding').catch(() => null),
  ]);
  const market = overview?.chainId === 1 ? await etherQuote() : null;
  return {
    overview,
    branding,
    market,
    chainName: branding?.displayName || overview?.chainName || CHAIN_NAME,
    now: Math.floor(Date.now() / 1000),
  };
};
