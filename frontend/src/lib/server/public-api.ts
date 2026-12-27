import { publicApiRoutes } from '../public-api.ts';

const parameters = new Map([
  ['{address}', /^0x[0-9a-f]{40}$/i],
  ['{hash}', /^0x[0-9a-f]{64}$/i],
  ['{height-or-hash}', /^(?:[0-9]+|0x[0-9a-f]{64})$/i],
  ['{id}', /^(?:[0-9]+|[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12})$/i],
  ['{kind}', /^(?:cross-chain|deposits|builder-requests|withdrawals|blobs|aa|authorizations|forks|uncles)$/],
]);

const routes = publicApiRoutes.map(([path, , method]) => ({
  parts: ('/api' + path.split('?')[0]).split('/').map((part) => parameters.get(part) ?? part),
  methods: method === 'POST' ? ['POST'] : ['GET', 'HEAD'],
}));

export async function proxyPublicApi(request: Request, baseUrl: string): Promise<Response> {
  // Match the same encoded path we forward. Never reconstruct it from decoded route params.
  const { pathname, search } = new URL(request.url);
  const parts = pathname.split('/');
  const allowed = routes.flatMap((route) =>
    route.parts.length === parts.length && route.parts.every((part, i) =>
      typeof part === 'string' ? part === parts[i] : part.test(parts[i])
    ) ? route.methods : []
  );
  if (!allowed.length) return Response.json({ error: 'Unknown endpoint' }, { status: 404 });
  if (!allowed.includes(request.method)) {
    return Response.json({ error: 'Method not allowed' }, {
      status: 405, headers: { allow: allowed.join(', ') },
    });
  }

  const target = baseUrl.replace(/\/$/, '') + pathname.slice('/api'.length) + search;
  const headers = new Headers();
  const contentType = request.headers.get('content-type');
  if (request.method === 'POST' && contentType) headers.set('content-type', contentType);

  // Use global fetch so the caller's cookies and credentials never reach the internal API.
  try {
    const response = await fetch(target, {
      method: request.method,
      headers,
      body: request.body,
      duplex: 'half',
      redirect: 'error',
      signal: AbortSignal.any([request.signal, AbortSignal.timeout(55_000)]),
    } as RequestInit);
    const outgoing = new Headers({ 'cache-control': 'no-store' });
    for (const name of ['content-type', 'content-disposition', 'x-content-type-options', 'cache-control', 'retry-after']) {
      const value = response.headers.get(name);
      if (value) outgoing.set(name, value);
    }
    return new Response(response.body, { status: response.status, headers: outgoing });
  } catch {
    return Response.json({ error: 'Explorer API unavailable' }, { status: 503 });
  }
}
