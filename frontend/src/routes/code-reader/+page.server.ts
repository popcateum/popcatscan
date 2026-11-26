import type { PageServerLoad } from './$types';
import { contractSource, contractChoices } from '#lib/server/more-contracts.ts';
export const load: PageServerLoad = async ({ fetch, url }) => {
  const address = (url.searchParams.get('a') ?? url.searchParams.get('address') ?? '').trim();
  const [loaded, choices] = await Promise.all([
    contractSource(fetch, address),
    contractChoices(fetch),
  ]);
  return { address, ...loaded, choices };
};
