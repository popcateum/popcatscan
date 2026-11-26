import { isHttpError } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
type Balance = {
  address: string;
  token: string | null;
  raw: string;
  decimals: number | null;
  block: number;
  hash: string;
  timestamp: number;
};
export const load: PageServerLoad = async ({ url, fetch }) => {
  const params = url.searchParams;
  const address = params.get('a') ?? '',
    token = params.get('token') ?? '',
    mode = params.get('at') ?? 'latest',
    block = params.get('block') ?? '',
    date = params.get('date') ?? '';
  const fields = { address, token, mode, block, date };
  let result: Balance | null = null;
  if (!address && !params.has('a')) return { fields, result, error: '' };
  try {
    if (!/^0x[\da-f]{40}$/i.test(address)) throw Error('Enter a 20-byte account address.');
    if (token && !/^0x[\da-f]{40}$/i.test(token))
      throw Error('Enter a valid token contract address.');
    const query = new URLSearchParams({ address });
    if (token) query.set('token', token);
    if (mode === 'block') {
      if (!/^\d+$/.test(block)) throw Error('Enter a nonnegative block number.');
      query.set('block', block);
    } else if (mode === 'date') {
      const time = Date.parse(date + 'T23:59:59Z');
      if (
        !/^\d{4}-\d{2}-\d{2}$/.test(date) ||
        Number.isNaN(time) ||
        new Date(time).toISOString().slice(0, 10) !== date
      )
        throw Error('Choose a valid UTC date.');
      query.set('timestamp', String(time / 1000));
    } else if (mode !== 'latest') throw Error('Choose an available block option.');
    result = await api<Balance>(fetch, '/tools/balance?' + query);
    return { fields, result, error: '' };
  } catch (e) {
    return { fields, result, error: isHttpError(e) ? e.body.message : (e as Error).message };
  }
};
