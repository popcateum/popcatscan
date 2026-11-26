import { error, json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { api } from '#lib/server/api.ts';
import type { Tx } from '#lib/types.ts';
export const GET: RequestHandler = async ({ url, fetch }) => {
  const hash = url.searchParams.get('hash') ?? '';
  if (!/^0x[\da-f]{64}$/i.test(hash)) error(400, 'Enter a transaction hash.');
  const { input, to } = await api<Tx>(fetch, '/tx/' + hash);
  return json({ input, to }, { headers: { 'cache-control': 'no-store' } });
};
