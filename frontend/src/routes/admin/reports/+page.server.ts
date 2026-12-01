import type { PageServerLoad } from './$types';
import { adminOp } from '#lib/server/admin.ts';
export const load: PageServerLoad = async (e) => {
  await e.parent();
  const status = e.url.searchParams.get('status') || 'all';
  const page = Number(e.url.searchParams.get('page') || 1);
  const filters = {
    kind: e.url.searchParams.get('kind') || '',
    category: e.url.searchParams.get('category') || '',
    address: e.url.searchParams.get('address')?.trim() || '',
  };
  const result = await adminOp(e, 'list_reports', { status, page, ...filters });
  return { queue: result, status, page, filters };
};
