import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import type { NameData } from '#lib/explore/data.ts';

export const load: PageServerLoad = async ({ fetch, url, depends }) => {
  depends('explore:names');
  return { result: await api<NameData>(fetch, '/more/names' + url.search) };
};
