import { error, json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { api } from '#lib/server/api.ts';

export const GET: RequestHandler = async ({ fetch, params }) => {
  if (!/^0x[0-9a-f]{64}$/i.test(params.id)) error(400, 'A block hash is required.');
  return json(await api(fetch, '/block/' + params.id + '/header'));
};
