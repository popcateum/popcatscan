import { adminOp } from '#lib/server/admin.ts';
import type { TokenImage } from '#lib/admin/token-images.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
  event.depends('explorer:admin-token-image');
  const token = await adminOp<TokenImage>(event, 'get_token_image', { address: event.params.address });
  return { token };
};
