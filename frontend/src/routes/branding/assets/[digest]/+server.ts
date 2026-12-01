import { error } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ fetch, params }) => {
  if (!/^[a-f0-9]{64}$/.test(params.digest)) error(404, 'Unknown brand asset');
  const res = await fetch(API_BASE_URL + '/branding/assets/' + params.digest);
  if (!res.ok) error(res.status, 'Brand asset unavailable');
  if (res.headers.get('content-type') !== 'image/webp') error(502, 'Unexpected image format');
  return new Response(res.body, {
    headers: {
      'content-type': 'image/webp',
      'cache-control': 'public, max-age=31536000, immutable',
      'x-content-type-options': 'nosniff',
    },
  });
};
