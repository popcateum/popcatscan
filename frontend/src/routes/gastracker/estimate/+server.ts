import { json } from '@sveltejs/kit';
import { api } from '#lib/server/api.ts';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ fetch, url }) => {
  const query = new URLSearchParams();
  for (const key of ['from', 'to', 'wei']) query.set(key, url.searchParams.get(key) ?? '');
  return json(await api(fetch, '/estimate-transfer?' + query), { headers: { 'cache-control': 'no-store' } });
};
