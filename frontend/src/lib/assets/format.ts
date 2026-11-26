import type { TokenMetadata } from './types';
import { short } from '#lib/format.ts';

export const zeroAddress = '0x0000000000000000000000000000000000000000';

export function nameOf(data: TokenMetadata) {
  return (
    data.name ||
    data.symbol ||
    (data.standard === 'ERC-20' ? 'Unnamed token' : 'Unnamed collection')
  );
}

export function tokenUrl(contract: string, tokenId: string | null = null) {
  return tokenId == null ? '/token/' + contract : '/nft/' + contract + '/' + encodeURIComponent(tokenId);
}

export function assetUnits(amount: string, decimals: number | null) {
  if (decimals == null || decimals === 0) return BigInt(amount).toLocaleString('en-US');
  const digits = amount.padStart(decimals + 1, '0');
  const whole = BigInt(digits.slice(0, -decimals)).toLocaleString('en-US');
  const fraction = digits.slice(-decimals).replace(/0+$/, '');
  return whole + (fraction ? '.' + fraction : '');
}

export function assetAmount(amount: string, decimals: number | null, symbol: string | null) {
  const unit = decimals == null ? 'base units' : symbol;
  return assetUnits(amount, decimals) + (unit ? ' ' + unit : '');
}

export function walletLabel(address: string) {
  return address === zeroAddress ? 'Null address' : short(address, 5);
}
