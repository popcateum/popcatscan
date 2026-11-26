import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import type { DexData } from '#lib/explore/data.ts';

export const load: PageServerLoad = async ({ fetch, url, depends }) => {
  depends('explore:dex');
  return { result: await api<DexData>(fetch, '/more/dex' + url.search) };
};
