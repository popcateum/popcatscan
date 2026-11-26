import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import type { VerifiedContract } from '#lib/blockchain/views.ts';

export const load: PageServerLoad = async ({ params, fetch }) => {
  if (!/^0x[0-9a-f]{40}$/i.test(params.address)) error(400, 'Invalid contract address.');
  const contract = await api<VerifiedContract>(
    fetch,
    '/blockchain/verified/' + params.address.toLowerCase(),
  );
  return { contract };
};
