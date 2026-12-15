import { fail, redirect } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';
import { sourceInput, SourceInputError } from './source-input';
import { api } from '#lib/server/api.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ fetch, url }) => {
  const address = url.searchParams.get('address') ?? '';
  const compilers = await api<{ versions: string[] }>(fetch, '/verification/compilers').catch(
    () => null,
  );
  return { address, versions: compilers?.versions ?? [] };
};

export const actions: Actions = {
  default: async ({ request, fetch }) => {
    const form = await request.formData();
    const address = String(form.get('address') ?? '').trim();
    const compiler = String(form.get('compiler') ?? '');
    const contract = String(form.get('contract') ?? '').trim();
    const mode = String(form.get('mode') ?? 'json');
    const constructorArguments = String(form.get('constructorArguments') ?? '').trim();
    const fields = { address, compiler, contract, mode, constructorArguments };
    if (!/^0x[a-fA-F0-9]{40}$/.test(address) || !contract || !compiler) {
      return fail(400, {
        ...fields,
        message: 'Enter a valid address, compiler version and contract target.',
      });
    }
    let input: unknown;
    try {
      input = await sourceInput(form, mode, contract);
    } catch (e) {
      if (e instanceof SourceInputError) return fail(e.status, { ...fields, message: e.message });
      return fail(400, { ...fields, message: 'The source input could not be read.' });
    }
    let id: string;
    try {
      const result = await fetch(API_BASE_URL.replace(/\/$/, '') + '/verification', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ address, compiler, contract, input, constructorArguments }),
        signal: AbortSignal.timeout(8000),
      });
      const data = await result.json().catch(() => null);
      if (!result.ok) {
        const status = result.status >= 400 && result.status <= 599 ? result.status : 503;
        return fail(status, {
          ...fields,
          message: data?.error ?? 'Unable to submit the source input.',
        });
      }
      if (typeof data?.id !== 'string') throw new Error('Missing ticket');
      id = data.id;
    } catch {
      return fail(503, {
        ...fields,
        message: 'The verification service is temporarily unavailable.',
      });
    }
    redirect(303, '/verifyContract/' + encodeURIComponent(id));
  },
};
