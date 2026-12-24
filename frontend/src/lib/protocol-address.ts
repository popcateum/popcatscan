export const systemAddress = '0xfffffffffffffffffffffffffffffffffffffffe';
export const systemPath = '/address/' + systemAddress;
export const systemMatch = {
  name: 'Protocol system address',
  detail: 'EIP-7708 · ' + systemAddress.slice(0, 6) + '…' + systemAddress.slice(-4),
  href: systemPath,
};

export function matchesSystem(query: string) {
  const term = query.trim().toLowerCase();
  if (term.startsWith('0x')) return term.length >= 10 && systemAddress.startsWith(term);
  return /^(?:eip[ -]?7708|(?:protocol[ _-])?system(?:[ _-]address)?)$/.test(term);
}

export function systemSearch(query: string, category: string, chainId?: number) {
  if (chainId !== 1213 || !['all', 'address', 'token'].includes(category) || !matchesSystem(query))
    return null;
  return systemMatch;
}
