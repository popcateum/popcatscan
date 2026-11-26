import { isHttpError } from '@sveltejs/kit';
import { api } from './api';
import type { VerifiedContract } from '#lib/blockchain/views.ts';

export async function lookup<T>(request: typeof fetch, path: string) {
  try {
    return { result: await api<T>(request, path), issue: '' };
  } catch (error) {
    return {
      result: null,
      issue: isHttpError(error) ? error.body.message : 'The explorer could not load this result.',
    };
  }
}
export async function contractSource(request: typeof fetch, input: string) {
  if (!input) return { result: null, issue: '' };
  if (!/^0x[0-9a-f]{40}$/i.test(input))
    return { result: null, issue: 'Enter a valid contract address.' };
  const { result, issue } = await lookup<VerifiedContract>(
    request,
    '/blockchain/verified/' + input.toLowerCase(),
  );
  return {
    result: result
      ? {
          name: result.name,
          address: result.address,
          main: result.sourcePath,
          files: result.sources,
        }
      : null,
    issue,
  };
}
export function contractChoices(request: typeof fetch) {
  return api<{ items: { address: string; name: string }[] }>(
    request,
    '/blockchain/verified?pageSize=25',
  )
    .then((data) => data.items.map(({ address, name }) => ({ address, name })))
    .catch(() => []);
}
