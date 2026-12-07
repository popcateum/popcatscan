import type { Tx } from '#lib/types.ts';

export { age, count as num, short } from '#lib/format.ts';
const utc = new Intl.DateTimeFormat('en-US', {
  month: 'short',
  day: '2-digit',
  year: 'numeric',
  hour: '2-digit',
  minute: '2-digit',
  second: '2-digit',
  hour12: false,
  timeZone: 'UTC',
});

export function datetime(seconds: number) {
  return utc.format(seconds * 1000) + ' UTC';
}

export function units(raw: string, decimals: number, precision = decimals) {
  const digits = BigInt(raw)
    .toString()
    .padStart(decimals + 1, '0');
  const whole = digits.slice(0, -decimals).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  const fraction = digits.slice(-decimals).slice(0, precision).replace(/0+$/, '');
  if (precision < decimals && whole === '0' && !fraction && BigInt(raw) > 0n) {
    return '< 0.' + '0'.repeat(precision - 1) + '1';
  }
  return fraction ? whole + '.' + fraction : whole;
}

export function method(tx: Tx) {
  if (!tx.to) return 'Contract creation';
  if (tx.input === '0x' || tx.input === '') return 'Transfer';
  if (tx.input.length < 10) return 'Call';
  return tx.input.slice(0, 10);
}

export function createdTokenLabel(tx: Tx) {
  const name = tx.contractTokenName?.trim();
  const symbol = tx.contractTokenSymbol?.trim();
  return name && symbol && name !== symbol ? `${name} (${symbol})` : name || symbol || null;
}

export function pageOf(url: URL) {
  const query = url.searchParams.get('page') ?? '';
  const page = Number(query);
  return /^\d+$/.test(query) && Number.isSafeInteger(page) && page >= 1 ? page : 1;
}
