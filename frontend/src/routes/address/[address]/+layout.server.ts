import { error } from '@sveltejs/kit';
import type { LayoutServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import type { AddressInfo } from '#lib/types.ts';
import type { WalletProfile } from '#lib/wallet/types.ts';

export const load: LayoutServerLoad = async ({ fetch, params }) => {
  if (!/^0x[0-9a-f]{40}$/i.test(params.address)) error(400, 'Invalid wallet address');
  const path = '/address/' + params.address.toLowerCase();
  const profile = await api<WalletProfile>(fetch, path + '/profile').catch(() => null);
  const account: AddressInfo = profile ?? (await api<AddressInfo>(fetch, path));
  return { account, profile };
};
