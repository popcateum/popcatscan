import type { PageServerLoad } from './$types';
import { adminOp } from '#lib/server/admin.ts';
export const load: PageServerLoad = async (e) => {
  await e.parent();
  return {
    audit: await adminOp(e, 'get_audit', { page: Number(e.url.searchParams.get('page') ?? 1) }),
  };
};
