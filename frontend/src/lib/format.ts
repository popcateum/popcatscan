const integer = new Intl.NumberFormat('en-US');
export const count = (value: number) => integer.format(value);
export const usd = (value: number, digits = 2) =>
  value.toLocaleString('en-US', {
    style: 'currency',
    currency: 'USD',
    maximumFractionDigits: digits,
    minimumFractionDigits: digits,
  });
export function gasPrice(value?: string | null) {
  if (value == null) return '—';
  const gwei = Number(value);
  const maximumFractionDigits = gwei > 0 && gwei < 0.00005 ? 9 : 4;
  return gwei.toLocaleString('en-US', { maximumFractionDigits });
}
export const short = (value: string, n = 6) =>
  value.length > n * 2 + 2 ? value.slice(0, n + 2) + '…' + value.slice(-n) : value;
export function age(timestamp: number, now: number) {
  const seconds = Math.max(0, now - timestamp);
  if (seconds < 60) return seconds + (seconds === 1 ? ' sec ago' : ' secs ago');
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return minutes + (minutes === 1 ? ' min ago' : ' mins ago');
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return hours + (hours === 1 ? ' hr ago' : ' hrs ago');
  const days = Math.floor(hours / 24);
  return days + (days === 1 ? ' day ago' : ' days ago');
}
export function amount(value: string) {
  const digits = value.padStart(19, '0');
  const whole = digits.slice(0, -18);
  const fraction = digits.slice(-18, -13).replace(/0+$/, '');
  if (BigInt(value) > 0n && whole === '0' && !fraction) return '<0.00001';
  return whole + (fraction ? '.' + fraction : '');
}
