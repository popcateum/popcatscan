import { error } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';

export async function api<T>(request: typeof fetch, path: string): Promise<T> {
  const origin = API_BASE_URL.replace(/\/$/, '');
  let response: Response;
  try {
    response = await request(origin + path, { signal: AbortSignal.timeout(7000) });
  } catch {
    error(503, 'The explorer API is temporarily unavailable.');
  }
  if (!response.ok) {
    const detail = await response.json().catch(() => ({}));
    error(
      response.status >= 400 && response.status <= 599 ? response.status : 502,
      detail.error ||
        detail.message ||
        (response.status === 404
          ? 'No matching record was found.'
          : 'Unable to load explorer data.'),
    );
  }
  return response.json();
}
