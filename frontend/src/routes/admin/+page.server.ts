import type { PageServerLoad } from './$types';
import { adminOp } from '#lib/server/admin.ts';
export const load: PageServerLoad = async (event) => {
  await event.parent();
  const [dashboard, network] = await Promise.all([
    adminOp(event, 'get_dashboard'),
    adminOp(event, 'get_indexer_status'),
  ]);
  return { dashboard, network };
};
