import { error } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';
import type { RequestHandler } from './$types';
export const POST: RequestHandler = async ({ request, params, fetch, url }) => {
  if (!['challenge', 'submit', 'mine'].includes(params.action))
    error(404, 'Unknown report request');
  if (request.headers.get('origin') !== url.origin) error(403, 'Origin mismatch');
  if (request.headers.get('content-type')?.split(';')[0] !== 'application/json')
    error(415, 'Use JSON');
  const bytes = await request.arrayBuffer();
  if (bytes.byteLength > 640 * 1024) error(413, 'Evidence is too large');
  const response = await fetch(API_BASE_URL.replace(/\/$/, '') + '/reports/' + params.action, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: bytes,
    signal: AbortSignal.timeout(18000),
  });
  return new Response(response.body, {
    status: response.status,
    headers: {
      'cache-control': 'private, no-store',
      'content-type': 'application/json',
      'x-content-type-options': 'nosniff',
    },
  });
};
