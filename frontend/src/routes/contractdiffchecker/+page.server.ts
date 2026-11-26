import { contractSource, contractChoices } from '#lib/server/more-contracts.ts';
import type { PageServerLoad } from './$types';
export const load: PageServerLoad = async ({ fetch, url }) => {
  const a1 = (url.searchParams.get('a1') ?? '').trim(),
    a2 = (url.searchParams.get('a2') ?? '').trim();
  const first = contractSource(fetch, a1);
  const [left, right, choices] = await Promise.all([
    first,
    a2 === a1 ? first : contractSource(fetch, a2),
    contractChoices(fetch),
  ]);
  return { a1, a2, left, right, choices };
};
