import { api } from './api';
export async function reportNotices(
  fetch: typeof globalThis.fetch,
  kind: string,
  address: string,
  tokenId = '',
) {
  return api<{ actions: string[] }>(
    fetch,
    '/reports/notice?' + new URLSearchParams({ kind, address, tokenId }),
  )
    .then((v) => v.actions)
    .catch(() => []);
}
