import { isHttpError } from '@sveltejs/kit';
import { api } from '#lib/server/api.ts';

export async function lookup<T>(
  fetch: typeof globalThis.fetch,
  route: string,
  params: URLSearchParams,
) {
  try {
    return { result: await api<T>(fetch, '/services/' + route + '?' + params), error: '' };
  } catch (e) {
    return {
      result: null,
      error: isHttpError(e) ? e.body.message : 'Unable to retrieve indexed records.',
    };
  }
}
export function clean(url: URL, keys: string[]) {
  const p = new URLSearchParams();
  for (const key of [...keys, 'page', 'pageSize']) {
    const val = url.searchParams.get(key)?.trim();
    if (val) p.set(key, val);
  }
  return p;
}
