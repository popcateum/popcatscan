import { json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { api } from '#lib/server/api.ts';
import type { Block, PageResult } from '#lib/types.ts';

export const GET: RequestHandler = async ({ fetch }) => {
  const { items } = await api<PageResult<Block>>(fetch, '/blocks?pageSize=1');
  return json({ hash: items[0]?.hash ?? null }, { headers: { 'cache-control': 'no-store' } });
};
