import assert from 'node:assert/strict';
import test from 'node:test';
import { exportJWK, generateKeyPair, SignJWT } from 'jose';
import { adminAccess } from '../src/lib/server/cloudflare-access.ts';

test('verifies the Access signature, issuer, audience and expiry against the team keys', async (t) => {
  const team = 'example.cloudflareaccess.com';
  const issuer = 'https://' + team;
  const audience = 'admin-app';
  const keys = await generateKeyPair('RS256');
  const jwk = await exportJWK(keys.publicKey);
  t.mock.method(globalThis, 'fetch', async (url) => {
    assert.equal(String(url), issuer + '/cdn-cgi/access/certs');
    return Response.json({ keys: [{ ...jwk, kid: 'test' }] });
  });
  const verify = adminAccess(team, audience);
  const claims = { iss: issuer, sub: 'user', aud: audience, exp: Math.floor(Date.now() / 1000) + 300 };
  const sign = (overrides, key = keys.privateKey) => new SignJWT({ ...claims, ...overrides })
    .setProtectedHeader({ alg: 'RS256', kid: 'test' }).sign(key);

  assert.equal(await verify(await sign({})), true);
  for (const invalid of [{ iss: 'https://other.example' }, { aud: 'other' }, { exp: 1 }, { exp: undefined }, { nbf: claims.exp + 300 }, { sub: undefined }]) {
    assert.equal(await verify(await sign(invalid)), false);
  }
  const untrusted = await generateKeyPair('RS256');
  assert.equal(await verify(await sign({}, untrusted.privateKey)), false);
  assert.equal(await verify(null), false);
  assert.equal(await verify('invalid'), false);
  assert.throws(() => adminAccess(team, ''));
  assert.throws(() => adminAccess('example.org', audience));
});
