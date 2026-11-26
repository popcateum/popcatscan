import type { PageServerLoad } from './$types';
import { lookup, contractChoices } from '#lib/server/more-contracts.ts';
interface Matches {
  items: { name: string; address: string; level: string; score: number }[];
  checked: number;
  total: number;
  matches: number;
  blockHash: string;
}
export const load: PageServerLoad = async ({ fetch, url }) => {
  const address = (url.searchParams.get('a') ?? url.searchParams.get('address') ?? '').trim(),
    level = url.searchParams.get('level') ?? 'all';
  const [choices, response] = await Promise.all([
    contractChoices(fetch),
    address
      ? lookup<Matches>(fetch, '/contract-tools/similar?' + new URLSearchParams({ address, level }))
      : { result: null, issue: '' },
  ]);
  return { address, level, choices, ...response };
};
