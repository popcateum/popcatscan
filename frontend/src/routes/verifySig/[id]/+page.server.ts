import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import type { Listing, SignatureRecord } from '#lib/more/services/types.ts';
export const load: PageServerLoad = async ({ params, fetch }) => {
  if (!/^[1-9]\d{0,17}$/.test(params.id)) error(404, 'Unknown signature.');
  const r = await api<Listing<SignatureRecord>>(fetch, '/services/signatures?q=' + params.id);
  if (!r.items.length) error(404, 'Unknown signature.');
  return { record: r.items[0] };
};
