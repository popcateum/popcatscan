import type { Handle } from '@sveltejs/kit/hooks';
export const handle: Handle = async ({ event, resolve }) => {
  const res = await resolve(event);
  if (/^\/admin(?:\/|$)/.test(event.url.pathname) || event.route.id?.startsWith('/admin')) {
    res.headers.set('cache-control', 'private, no-store');
    res.headers.set('x-robots-tag', 'noindex, nofollow');
    res.headers.set('x-frame-options', 'DENY');
    res.headers.set('referrer-policy', 'same-origin');
  }
  return res;
};
