import type { PageServerLoad } from './$types';
import { adminOp } from '#lib/server/admin.ts';
export const load: PageServerLoad = async (e) => {
  await e.parent();
  const evidencePage = Number(e.url.searchParams.get('page') ?? 1);
  return {
    evidencePage,
    item: await adminOp(e, 'get_report_context', {
      report_id: e.params.id,
      include_images: true,
      evidence_page: evidencePage,
      evidence_id: e.url.searchParams.get('evidence'),
    }),
  };
};
