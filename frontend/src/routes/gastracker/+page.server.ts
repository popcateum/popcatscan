import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import type { GasData } from '#lib/explore/data.ts';

export const load: PageServerLoad = async ({ fetch, url, depends }) => {
  depends('explore:gas');
  return { result: await api<GasData>(fetch, '/more/gas' + url.search) };
};
