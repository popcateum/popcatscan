import { fail } from '@sveltejs/kit';
import { API_BASE_URL } from '$app/env/private';
import type { Actions } from './$types';

export const actions: Actions = {
  default: async ({ fetch, request }) => {
    const fields = await request.formData();
    const source = String(fields.get('source') ?? ''),
      version = String(fields.get('version') ?? '');
    const input = { source, version };
    if (new TextEncoder().encode(source).length > 98304 || !source.trim())
      return fail(400, { ...input, error: 'Enter up to 96 KiB of Vyper code.' });
    try {
      const res = await fetch(API_BASE_URL + '/contract-tools/vyper', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(input),
        signal: AbortSignal.timeout(38_000),
      });
      const output = await res.json();
      if (!res.ok)
        return fail(res.status, {
          ...input,
          error: output.error ?? 'The compiler could not finish.',
        });
      return {
        ...input,
        artifacts: {
          abi: JSON.stringify(output.abi, null, 2),
          bytecode: String(output.bytecode),
          runtime: String(output.bytecode_runtime),
        },
      };
    } catch {
      return fail(503, { ...input, error: 'The compiler is temporarily unavailable.' });
    }
  },
};
