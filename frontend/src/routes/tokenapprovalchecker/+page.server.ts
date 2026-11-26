import type { PageServerLoad } from './$types';
import { clean, lookup } from '#lib/more/services/load.ts';
import type { ApprovalPage } from '#lib/more/services/types.ts';
export const load: PageServerLoad = async ({ url, fetch }) => {
  const q = clean(url, ['owner', 'standard']);
  const owner = q.get('owner') ?? url.searchParams.get('search') ?? '';
  q.set('owner', owner);
  return {
    owner,
    standard: q.get('standard') ?? '',
    path: url.pathname + url.search,
    ...(owner ? await lookup<ApprovalPage>(fetch, 'approvals', q) : { result: null, error: '' }),
  };
};
