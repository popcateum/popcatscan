import type { PageServerLoad } from './$types';
import { adminOp } from '#lib/server/admin.ts';
export const load: PageServerLoad = async (e) => {
  await e.parent();
  const status = e.url.searchParams.get('status') || 'pending';
  const page = Number(e.url.searchParams.get('page') || 1);
  const result = await adminOp(e, 'list_submissions', { status, page });
  return { queue: result, status, page };
};
