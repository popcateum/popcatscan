import { fail, redirect } from '@sveltejs/kit';
import { adminRequest, sessionCookie, safeNext } from '#lib/server/admin.ts';
import type { Actions } from './$types';
export const actions: Actions = {
  default: async (event) => {
    const form = await event.request.formData();
    const res = await adminRequest(event, 'login', {
      login: form.get('login'),
      password: form.get('password'),
    });
    if (!res.ok) return fail(res.status, { issue: await res.text() });
    const { session } = await res.json();
    event.cookies.set(sessionCookie, session, {
      httpOnly: true,
      sameSite: 'lax',
      secure: event.url.protocol === 'https:',
      path: '/admin',
      maxAge: 8 * 3600,
    });
    redirect(303, safeNext(event.url.searchParams.get('next')));
  },
};
