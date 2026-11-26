import { api } from '#lib/server/api.ts';
import { daysParam, type Statistics } from '#lib/resources/data.ts';
import type { PageServerLoad } from './$types';
export const load: PageServerLoad = async ({ fetch, url }) => ({
  stats: await api<Statistics>(fetch, '/resources/stats?days=' + daysParam(url, 30)),
});
