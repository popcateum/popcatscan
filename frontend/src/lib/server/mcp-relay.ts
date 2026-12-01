import { API_BASE_URL } from '$app/env/private';
import { json, type RequestHandler } from '@sveltejs/kit';

const urls = new Set([
  '/mcp',
  '/oauth/authorize',
  '/oauth/token',
  '/oauth/revoke',
  '/.well-known/oauth-authorization-server',
  '/.well-known/oauth-protected-resource',
  '/.well-known/oauth-protected-resource/mcp',
]);
const requestHeaders = [
  'accept',
  'authorization',
  'origin',
  'content-type',
  'mcp-protocol-version',
  'mcp-method',
  'mcp-name',
  'mcp-session-id',
  'last-event-id',
  'mcp-client-info',
  'mcp-client-capabilities',
];
const responseHeaders = [
  'content-type',
  'cache-control',
  'location',
  'allow',
  'www-authenticate',
  'mcp-protocol-version',
  'mcp-session-id',
  'retry-after',
  'vary',
  'access-control-allow-origin',
  'access-control-allow-methods',
  'access-control-allow-headers',
  'access-control-expose-headers',
];

export const relay: RequestHandler = async ({ request, url }) => {
  if (!urls.has(url.pathname)) return json({ error: 'Unknown endpoint' }, { status: 404 });
  const upstream = new URL(url.pathname + url.search, new URL(API_BASE_URL).origin);
  const headers = new Headers();
  for (const key of requestHeaders) {
    const value = request.headers.get(key);
    if (value) headers.set(key, value);
  }
  try {
    const limit = url.pathname === '/mcp' ? 512 * 1024 : 8192;
    if (Number(request.headers.get('content-length')) > limit)
      return json({ error: 'Request is too large' }, { status: 413 });
    const bytes = request.method === 'POST' ? await request.arrayBuffer() : undefined;
    if (bytes && bytes.byteLength > limit)
      return json({ error: 'Request is too large' }, { status: 413 });
    const res = await fetch(upstream, {
      method: request.method,
      headers,
      body: bytes,
      redirect: 'manual',
      signal: AbortSignal.timeout(50000),
    });
    const outgoing = new Headers();
    for (const key of responseHeaders) {
      const value = res.headers.get(key);
      if (value) outgoing.set(key, value);
    }
    outgoing.set('cache-control', 'no-store');
    return new Response(res.body, { status: res.status, headers: outgoing });
  } catch {
    return json(
      { error: 'MCP service unavailable' },
      { status: 503, headers: { 'cache-control': 'no-store' } },
    );
  }
};
