import type { PageServerLoad } from './$types';
import { adminOp } from '#lib/server/admin.ts';
export const load: PageServerLoad = async (e) => {
  await e.parent();
  return { item: await adminOp(e, 'get_submission_preview', { submission_id: e.params.id }) };
};
