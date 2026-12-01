import { reportNotices } from '#lib/server/report-notices.ts';
import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import { loadContractCode } from '#lib/server/contract-code.ts';

export const load: PageServerLoad = async ({ params, fetch, url }) => {
  if (!/^0x[0-9a-f]{40}$/i.test(params.address)) error(400, 'Invalid contract address.');
  const address = params.address.toLowerCase();
  const workspace = await loadContractCode(fetch, address, url.searchParams.get('view'));
  if (!workspace.verifiedName) error(404, 'No verified source for this contract.');
  return { notices: await reportNotices(fetch,'contract',address), address, name: workspace.verifiedName, workspace };
};
