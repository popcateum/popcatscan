import { defineParams } from '@sveltejs/kit/params';
import { isBlockchainView } from '#lib/blockchain/views.ts';

export const params = defineParams({
  blockchain: (slug) => (isBlockchainView(slug) ? slug : undefined),
});
