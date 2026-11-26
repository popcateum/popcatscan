import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import { boards, daysParam, rankingDays, type Statistics } from '#lib/resources/data.ts';
export const load: PageServerLoad = async ({ fetch, url }) => ({
  stats: await api<Statistics>(fetch, '/resources/stats?days=' + daysParam(url, 7, rankingDays)),
  selected: boards.find((b) => b.key === url.searchParams.get('board'))?.key ?? 'senders',
});
