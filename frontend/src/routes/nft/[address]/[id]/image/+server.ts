import { error } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ fetch, params }) => {
  const response = await fetch(API_BASE_URL.replace(/\/$/, '') + '/nft/' + encodeURIComponent(params.address)
    + '/' + encodeURIComponent(params.id) + '/image', { signal: AbortSignal.timeout(7000) });
  if (!response.ok) error(response.status === 404 ? 404 : 503, 'NFT preview unavailable.');
  return new Response(response.body, { headers: {
    'content-type': 'image/png', 'cache-control': 'no-cache', 'x-content-type-options': 'nosniff',
  } });
};
