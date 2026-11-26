import { API_BASE_URL } from '$app/env/private';
import type { RequestHandler } from './$types';
export const GET: RequestHandler = async ({ fetch, url }) => {
  const res = await fetch(API_BASE_URL.replace(/\/$/, '') + '/tools/export?' + url.searchParams, {
    signal: AbortSignal.timeout(20000),
  });
  const headers = new Headers({
    'content-type': res.headers.get('content-type') ?? 'text/csv',
    'cache-control': 'no-store',
  });
  const filename = res.headers.get('content-disposition');
  if (filename) headers.set('content-disposition', filename);
  return new Response(res.body, { status: res.status, headers });
};
