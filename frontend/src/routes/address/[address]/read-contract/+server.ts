import { error } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ fetch, request, params }) => {
  if (!/^0x[\da-f]{40}$/i.test(params.address)) error(400, 'Invalid contract address');
  if (request.headers.get('content-type')?.split(';')[0] !== 'application/json') error(415, 'Expected JSON');
  let reply: Response;
  try {
    reply = await fetch(API_BASE_URL.replace(/\/$/, '') + '/contract/' + params.address + '/read', {
      method: 'POST', headers: { 'content-type': 'application/json' }, body: request.body,
      duplex: 'half', signal: AbortSignal.timeout(12_000),
    } as RequestInit);
  } catch {
    error(503, 'The PopcatScan read service is temporarily unavailable.');
  }
  return new Response(reply.body, {
    status: reply.status,
    headers: { 'content-type': reply.headers.get('content-type') ?? 'application/json', 'cache-control': 'no-store' }
  });
};
