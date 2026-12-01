import { error, redirect } from '@sveltejs/kit';
import { adminRequest, sessionCookie, type Staff } from '#lib/server/admin.ts';
import type { LayoutServerLoad } from './$types';
export const load: LayoutServerLoad = async (event) => {
  const publicForm = event.url.pathname === '/admin/login' || event.url.pathname === '/admin/setup';
  let staff: Staff | null = null;
  if (event.cookies.get(sessionCookie)) {
    const res = await adminRequest(event, 'session');
    if (res.ok) staff = await res.json();
    else if (res.status === 401) event.cookies.delete(sessionCookie, { path: '/admin' });
    else error(res.status, 'Could not check the administrator session.');
  }
  if (!staff && !publicForm)
    redirect(303, '/admin/login?next=' + encodeURIComponent(event.url.pathname + event.url.search));
  return { staff };
};
