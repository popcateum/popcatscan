import type { RequestHandler } from './$types';
import { error } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';
export const POST: RequestHandler = async ({ request, url, fetch }) => {
  if (request.headers.get('origin') !== url.origin) error(403, 'Open this form on PopcatScan.');
  if (request.headers.get('content-type')?.split(';')[0] !== 'application/json')
    error(415, 'Expected JSON.');
  const res = await fetch(API_BASE_URL.replace(/\/$/, '') + '/services/signatures', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: request.body,
    duplex: 'half',
  } as RequestInit);
  return new Response(res.body, {
    status: res.status,
    headers: { 'content-type': 'application/json', 'cache-control': 'no-store' },
  });
};
