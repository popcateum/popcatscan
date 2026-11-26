import { error, json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { api } from '#lib/server/api.ts';
import type { ContractInterface } from '#lib/detail/contract-views.ts';

export const GET: RequestHandler = async ({ fetch, params, url }) => {
  if (!/^0x[\da-f]{40}$/i.test(params.address)) error(400, 'Invalid contract address');
  const proxy = url.searchParams.get('proxy') ?? 'false';
  if (proxy !== 'true' && proxy !== 'false') error(400, 'Invalid proxy mode');
  const target = await api<ContractInterface>(fetch, '/contract/' + params.address + '/interface?proxy=' + proxy);
  return json(target, { headers: { 'cache-control': 'no-store' } });
};
