import type { Handle } from '@sveltejs/kit/hooks';
import { CF_ACCESS_AUD, CF_ACCESS_REQUIRED, CF_ACCESS_TEAM_DOMAIN } from '$app/env/private';
import { adminAccess } from '#lib/server/cloudflare-access.ts';

const adminPath = /^\/admin(?:\/|$)/;
const verifyAccess = CF_ACCESS_REQUIRED || CF_ACCESS_TEAM_DOMAIN || CF_ACCESS_AUD
  ? adminAccess(CF_ACCESS_TEAM_DOMAIN, CF_ACCESS_AUD)
  : null;

export const handle: Handle = async ({ event, resolve }) => {
  if (!adminPath.test(event.url.pathname) && !adminPath.test(event.route.id ?? '')) {
    return resolve(event);
  }

  const denied = verifyAccess && !(await verifyAccess(event.request.headers.get('Cf-Access-Jwt-Assertion')));
  const res = denied
    ? new Response('Sign in through Cloudflare Access to open administration.', { status: 403 })
    : await resolve(event);

  res.headers.set('cache-control', 'private, no-store');
  res.headers.set('x-robots-tag', 'noindex, nofollow');
  res.headers.set('x-frame-options', 'DENY');
  res.headers.set('referrer-policy', 'same-origin');
  return res;
};
