import { error } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';
import type { RequestHandler } from './$types';
export const POST: RequestHandler = async ({ fetch, request, url }) => {
  if (request.headers.get('origin') !== url.origin)
    error(403, 'Open the broadcast form on this explorer.');
  if (request.headers.get('content-type')?.split(';')[0] !== 'application/json')
    error(415, 'Expected JSON.');
  const res = await fetch(API_BASE_URL.replace(/\/$/, '') + '/tools/broadcast', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: request.body,
    duplex: 'half',
    signal: AbortSignal.timeout(15000),
  } as RequestInit);
  return new Response(res.body, {
    status: res.status,
    headers: { 'content-type': 'application/json', 'cache-control': 'no-store' },
  });
};
