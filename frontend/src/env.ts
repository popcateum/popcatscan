import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
  API_BASE_URL: { schema: (value) => value || 'http://127.0.0.1:8080/api' },
  POPCORNSCAN_URL: { schema: (value) => value || "https://popcornscan.popcateum.org" },
  CF_ACCESS_REQUIRED: { schema: (value) => value === 'true' },
  CF_ACCESS_TEAM_DOMAIN: { schema: (value) => value || '' },
  CF_ACCESS_AUD: { schema: (value) => value || '' },
  CHAIN_NAME: { schema: (value) => value || 'Ethereum Mainnet' },
  DESIGN_MODE: {
    public: true,
    schema: (value) => (value?.trim().toLowerCase() === 'popcateum' ? 'popcateum' : 'classic'),
  },
  PUBLIC_CURRENCY_SYMBOL: { public: true, schema: (value) => value || 'ETH' },
});
