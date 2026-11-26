import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import { daysParam, rankingDays, rankingSections, type Statistics } from '#lib/resources/data.ts';
export const load: PageServerLoad = async ({ fetch, url }) => ({
  section:
    rankingSections.find((s) => s.toLowerCase() === url.searchParams.get('section')) ?? 'Overview',
  stats: await api<Statistics>(fetch, '/resources/stats?days=' + daysParam(url, 1, rankingDays)),
});
