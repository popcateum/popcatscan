import { error, type RequestEvent } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';

type ServerContext = Pick<RequestEvent, 'cookies' | 'fetch'>;
export const sessionCookie = 'popcatscan_admin';
export type Staff = { id: string; login: string; role: 'owner' | 'reviewer' | 'viewer' };

export async function adminRequest(event: ServerContext, path: string, args?: unknown) {
  const session = event.cookies.get(sessionCookie);
  const headers = new Headers({ Accept: 'application/json' });
  if (session) headers.set('Authorization', 'Bearer ' + session);
  if (args !== undefined) headers.set('Content-Type', 'application/json');
  try {
    return await event.fetch(API_BASE_URL.replace(/\/$/, '') + '/admin/' + path, {
      method: args === undefined ? 'GET' : 'POST',
      headers,
      body: args === undefined ? undefined : JSON.stringify(args),
      redirect: 'error',
      cache: 'no-store',
      signal: AbortSignal.timeout(45000),
    });
  } catch {
    error(503, 'The administration API is unavailable.');
  }
}
export async function adminOp<T = Record<string, any>>(
  event: ServerContext,
  name: string,
  args: unknown = {},
): Promise<T> {
  const res = await adminRequest(event, 'op/' + encodeURIComponent(name), args);
  if (!res.ok) error(res.status, (await res.text()).slice(0, 400) || 'Operation failed.');
  return res.json();
}
export function safeNext(input: string | null) {
  if (!input || input.includes('\\') || /[\r\n]/.test(input)) return '/admin';
  const base = new URL('https://admin.invalid');
  try {
    const target = new URL(input, base);
    if (
      target.origin === base.origin &&
      /^\/admin(?:\/|$)/.test(target.pathname) &&
      !/^\/admin\/(?:login|setup|logout)(?:\/|$)/.test(target.pathname)
    )
      return target.pathname + target.search;
  } catch {
    /* fall through to the dashboard */
  }
  return '/admin';
}
