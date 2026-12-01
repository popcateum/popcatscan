import type { PageServerLoad } from './$types';
import { adminOp } from '#lib/server/admin.ts';
import type { Settings } from '#lib/admin/settings.ts';
export const load: PageServerLoad = async (event) => ({
  settings: (await adminOp(event, 'get_settings', {})) as Settings,
});
