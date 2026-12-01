import { fail, isHttpError, redirect } from '@sveltejs/kit';
import { adminOp } from '#lib/server/admin.ts';
import type { Actions, PageServerLoad } from './$types';
export const load: PageServerLoad = async (event) => {
  await event.parent();
  const id = event.url.searchParams.get('request');
  return {
    consent: await adminOp<{ id: string; name: string; scopes: string[]; redirectUri: string }>(
      event,
      'mcp_manage_consent_info',
      { id },
    ),
  };
};
export const actions: Actions = {
  default: async (event) => {
    const f = await event.request.formData();
    let result: { location: string };
    try {
      result = await adminOp(event, 'mcp_manage_consent', {
        id: event.url.searchParams.get('request'),
        approve: f.get('decision') === 'approve',
      });
    } catch (e) {
      if (isHttpError(e)) return fail(e.status, { error: e.body.message });
      throw e;
    }
    redirect(303, result.location, { external: true });
  },
};
