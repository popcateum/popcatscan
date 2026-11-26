import { error } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ fetch, params }) => {
  if (!/^0x[\da-f]{40}$/i.test(params.address)) error(404, 'Unknown token');
  const response = await fetch(API_BASE_URL + '/token/' + params.address + '/logo');
  if (!response.ok) error(response.status, 'Logo unavailable');
  const type = response.headers.get('content-type')?.split(';')[0].trim().toLowerCase();
  if (type !== 'image/webp' && type !== 'image/png') error(502, 'Unexpected logo format');
  return new Response(response.body, {
    headers: {
      'content-type': type,
      'x-content-type-options': 'nosniff',
      'cache-control': 'public, max-age=60',
    },
  });
};
