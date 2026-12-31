import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import type { NameData } from '#lib/explore/data.ts';
import { isPnsQuery, supportsPns } from '#lib/pns.ts';
import { pns } from '#lib/server/pns.ts';

export const load: PageServerLoad = async ({ fetch, url, depends, parent }) => {
  depends('explore:names');
  const q = url.searchParams.get('q')?.trim() ?? '';
  const { overview } = await parent();
  const domain = supportsPns(overview) && isPnsQuery(q);
  const current = domain || (supportsPns(overview) && /^0x[0-9a-f]{40}$/i.test(q));
  const params = new URLSearchParams(url.searchParams);
  if (domain) params.delete('q');
  const [result, match] = await Promise.all([
    api<NameData>(fetch, '/more/names?' + params),
    current ? pns.lookup(overview, q) : null,
  ]);
  return { result, match, q, domain };
};
