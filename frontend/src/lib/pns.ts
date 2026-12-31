import type { Overview } from './types.ts';

export type PnsNetwork = Pick<Overview, 'chainId' | 'dataMode'> | null | undefined;
export const supportsPns = (network: PnsNetwork) =>
  network?.chainId === 1213 && network.dataMode === 'live';
export const isPnsQuery = (text: string) => /\.popcat\.me\.?$/i.test(text.trim());

export function pnsName(input: string) {
  const name = input.trim().normalize('NFC').toLowerCase().replace(/\.$/, '');
  if (!name.endsWith('.popcat.me') || new TextEncoder().encode(name).length > 253) return null;
  const labels = name.split('.').slice(0, -2);
  for (const label of labels) {
    if (/^[가-힣]{1,21}$/.test(label)) continue;
    if (
      !/^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/.test(label) ||
      label.slice(2, 4) === '--' ||
      /^(?:0x[0-9a-f]{4}|[0-9a-f]{40}$)/.test(label)
    ) return null;
  }
  return name;
}
