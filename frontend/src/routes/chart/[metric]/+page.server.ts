import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import { charts } from '#lib/resources/charts.ts';
import { daysParam, type Statistics } from '#lib/resources/data.ts';

function utcDay(raw: string) {
  const timestamp = Date.parse(raw + 'T00:00:00Z');
  if (!/^\d{4}-\d{2}-\d{2}$/.test(raw) || !Number.isFinite(timestamp) || timestamp < 0) return null;
  return new Date(timestamp).toISOString().slice(0, 10) === raw ? timestamp / 1000 : null;
}

export const load: PageServerLoad = async ({ fetch, params, url }) => {
  const chart = charts.find((c) => c.slug === params.metric);
  if (!chart) error(404, 'Chart not found.');
  const from = url.searchParams.get('from') || '';
  const to = url.searchParams.get('to') || '';
  let fromTimestamp: number | null = null;
  let rangeError = '';
  const query = new URLSearchParams({ days: String(daysParam(url, 30)) });
  if (from || to) {
    const first = utcDay(from),
      last = utcDay(to);
    const days = first !== null && last !== null ? (last - first) / 86400 + 1 : 0;
    if (days < 1 || days > 90 || first === null || last === null) {
      rangeError = 'Choose a start and end date covering 1 to 90 UTC days.';
    } else {
      fromTimestamp = first;
      query.set('days', String(days));
      query.set('end', String(last + 86399));
    }
  }
  const stats = await api<Statistics>(fetch, '/resources/stats?' + query);
  if (fromTimestamp !== null) {
    stats.history = stats.history.filter((day) => day.date >= from && day.date <= to);
    if (!stats.history.length) {
      stats.startTimestamp = null;
      stats.endTimestamp = null;
    } else if (stats.startTimestamp !== null) {
      stats.startTimestamp = Math.max(fromTimestamp, stats.startTimestamp);
    }
  }
  return { chart, stats, from, to, rangeError };
};
