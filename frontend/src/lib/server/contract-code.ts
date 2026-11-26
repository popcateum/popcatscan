import { isHttpError } from '@sveltejs/kit';
import type { VerifiedContract, Implementation } from '#lib/blockchain/views.ts';
import { api } from './api';
import { asProxy, isContractView, type ContractInterface, type ContractWorkspaceData } from '#lib/detail/contract-views.ts';

export function loadImplementation(fetch: typeof globalThis.fetch, address: string) {
  return api<Implementation | null>(fetch, '/contract/' + address + '/implementation').catch(
    () => null,
  );
}

export async function loadContractCode(fetch: typeof globalThis.fetch, address: string, requestedView: string | null): Promise<ContractWorkspaceData> {
  const view = isContractView(requestedView) ? requestedView : 'code';
  let interfaceError: string | null = null;
  const path = '/blockchain/verified/' + address;
  const source = view === 'code'
    ? api<VerifiedContract>(fetch, path).then(contract => ({ contract, verifiedName: contract.name }))
    : api<Pick<VerifiedContract, 'name'>>(fetch, path + '?summary=true')
      .then(({ name }) => ({ contract: null, verifiedName: name }));
  const [verification, implementation, interaction] = await Promise.all([
    source.catch((e) => {
      if (isHttpError(e, 404)) return { contract: null, verifiedName: null };
      throw e;
    }),
    loadImplementation(fetch, address),
    view === 'code' ? null : api<ContractInterface>(
      fetch, '/contract/' + address + '/interface?proxy=' + asProxy(view),
    ).catch((e) => {
      interfaceError = isHttpError(e) ? e.body.message : 'The contract interface could not be loaded.';
      return null;
    }),
  ]);
  return { ...verification, implementation, view, interaction, interfaceError };
}
