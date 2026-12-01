import type { PageServerLoad } from './$types';
import { adminOp } from '#lib/server/admin.ts';
export const load: PageServerLoad = async (e) => {
  await e.parent();
  return { accounts: await adminOp(e, 'list_admins') };
};
