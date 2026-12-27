import assert from 'node:assert/strict';
import test from 'node:test';
import { publicApiRoutes } from '../src/lib/public-api.ts';
import { proxyPublicApi } from '../src/lib/server/public-api.ts';

const base = 'http://api:8080/api/';
const address = '0x' + 'ab'.repeat(20);
const hash = '0x' + '12'.repeat(32);
const uuid = '12345678-1234-1234-1234-0123456789ab';
const send = (path, init) => proxyPublicApi(new Request('https://scan.example/api/' + path, init), base);

test('only documented methods and paths reach the backend', async (t) => {
  const upstream = t.mock.method(globalThis, 'fetch', async () => Response.json({}));
  for (const path of [
    '', 'admin', 'admin/session', 'admin/login', 'admin/logout', 'admin/setup', 'admin/op/settings',
    'ADMIN/session', '%61dmin/session', 'admin%2Flogin', '/admin/session', 'blocks/../admin/login',
    'block/%2e%2e/admin/login', 'address/..%2fadmin/session', 'block/1%252f..%252fadmin',
    'blockchain/unknown', 'reports/submit', 'branding', 'health', 'new-internal-endpoint',
  ]) {
    for (const method of ['GET', 'POST', 'HEAD']) {
      assert.equal((await send(path, { method })).status, 404, path);
    }
  }
  for (const [path, method, allow] of [
    ['overview', 'POST', 'GET, HEAD'], ['tools/broadcast', 'GET', 'POST'],
    ['verification', 'HEAD', 'POST'], ['services/signatures', 'DELETE', 'GET, HEAD, POST'],
  ]) {
    const res = await send(path, { method });
    assert.equal(res.status, 405);
    assert.equal(res.headers.get('allow'), allow);
  }
  assert.equal(upstream.mock.callCount(), 0);
});

test('all published routes accept their documented method and preserve the query', async (t) => {
  const upstream = t.mock.method(globalThis, 'fetch', async () => new Response(null));
  for (const [template, , method = 'GET'] of publicApiRoutes) {
    const path = template.slice(1).replace('{address}', address).replace('{hash}', hash)
      .replace('{height-or-hash}', '42').replace('{kind}', 'builder-requests')
      .replace('{id}', template.startsWith('/nft/') ? '20' : uuid)
      .replace('{query}', 'a%2Fb%20c');
    assert.equal((await send(path, { method })).status, 200, path);
    const [target, init] = upstream.mock.calls.at(-1).arguments;
    assert.equal(target, base + path);
    assert.equal(init.method, method);
  }
  assert.equal((await send('block/' + hash, { method: 'HEAD' })).status, 200);
  assert.equal(upstream.mock.calls.at(-1).arguments[1].method, 'HEAD');
});

test('POST streams JSON without credentials and preserves backend error responses', async (t) => {
  const body = '{"input":"example"}';
  const upstream = t.mock.method(globalThis, 'fetch', async () =>
    Response.json({ error: 'Invalid input' }, { status: 422, headers: { 'set-cookie': 'private=1' } })
  );
  const res = await send('verification', {
    method: 'POST', body,
    headers: {
      'content-type': 'application/json', authorization: 'Bearer private', cookie: 'session=private',
      'cf-access-jwt-assertion': 'private', 'x-forwarded-host': 'other.example',
    },
  });
  const [target, init] = upstream.mock.calls[0].arguments;
  assert.equal(target, base + 'verification');
  assert.equal(init.redirect, 'error');
  assert.deepEqual(Object.fromEntries(init.headers), { 'content-type': 'application/json' });
  assert.equal(await new Response(init.body).text(), body);
  assert.equal(res.status, 422);
  assert.equal(res.headers.get('set-cookie'), null);
  assert.deepEqual(await res.json(), { error: 'Invalid input' });
});

test('preserves downloads and hides upstream connection errors', async (t) => {
  const upstream = t.mock.method(globalThis, 'fetch', async () => new Response('a,b\n', {
    headers: { 'content-type': 'text/csv', 'content-disposition': 'attachment; filename=data.csv' },
  }));
  const res = await send('tools/export?type=tx&page=1&page=2');
  assert.equal(upstream.mock.calls[0].arguments[0], base + 'tools/export?type=tx&page=1&page=2');
  assert.equal(res.headers.get('content-type'), 'text/csv');
  assert.equal(res.headers.get('content-disposition'), 'attachment; filename=data.csv');
  assert.equal(await res.text(), 'a,b\n');
  upstream.mock.mockImplementation(async () => { throw new Error(base); });
  const failed = await send('overview');
  assert.equal(failed.status, 503);
  assert.equal((await failed.text()).includes(base), false);
});
