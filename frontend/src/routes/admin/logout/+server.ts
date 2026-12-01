import { error, redirect } from '@sveltejs/kit';
import { adminRequest, sessionCookie } from '#lib/server/admin.ts';
import type { RequestHandler } from './$types';
export const POST: RequestHandler = async (event) => {
  if (event.request.headers.get('origin') !== event.url.origin) error(403, 'Invalid origin.');
  await adminRequest(event, 'logout', {});
  event.cookies.delete(sessionCookie, { path: '/admin' });
  redirect(303, '/admin/login');
};
