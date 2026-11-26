import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import type { NodeData } from '#lib/explore/data.ts';

export const load: PageServerLoad = async ({ fetch, url, depends }) => {
  depends('explore:nodes');
  return { result: await api<NodeData>(fetch, '/more/nodes' + url.search) };
};
