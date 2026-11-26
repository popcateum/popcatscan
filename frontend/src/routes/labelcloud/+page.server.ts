import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import type { LabelData } from '#lib/explore/data.ts';

export const load: PageServerLoad = async ({ fetch, url, depends }) => {
  depends('explore:labels');
  return { result: await api<LabelData>(fetch, '/more/labels' + url.search) };
};
