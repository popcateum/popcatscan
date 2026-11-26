import { error } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ fetch, request, params, url }) => {
  if (
    !/^0x[\da-f]{40}$/i.test(params.address) ||
    !['challenge', 'submissions'].includes(params.action)
  ) {
    error(404, 'Unknown token profile action');
  }
  if (request.headers.get('origin') !== url.origin) error(403, 'Open the form on this explorer');
  if (request.headers.get('content-type')?.split(';')[0] !== 'application/json')
    error(415, 'Expected JSON');
  const upstream = await fetch(
    API_BASE_URL + '/token/' + params.address + '/profile/' + params.action,
    {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: request.body,
      // Node's fetch requires duplex when streaming an incoming request.
      duplex: 'half',
    } as RequestInit,
  );
  return new Response(upstream.body, {
    status: upstream.status,
    headers: {
      'content-type': 'application/json',
      'cache-control': 'no-store',
    },
  });
};
