import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
  API_BASE_URL: { schema: (value) => value || 'http://127.0.0.1:8080/api' },
  CHAIN_NAME: { schema: (value) => value || 'Ethereum Mainnet' },
  PUBLIC_CURRENCY_SYMBOL: { public: true, schema: (value) => value || 'ETH' },
});
