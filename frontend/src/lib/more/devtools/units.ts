// Move the decimal point on the input string to retain arbitrary precision,
// including sub-wei denominations that a decimal calculator can still express.
export function convertUnit(value: string, source: number, target: number): string {
  const text = value.trim();
  if (!text) return '';
  if (!/^(?:\d+(?:\.\d*)?|\.\d+)$/.test(text) || text.length > 256)
    throw new Error('Enter a nonnegative decimal with at most 256 characters.');
  const [whole, fraction = ''] = text.split('.');
  const digits = whole + fraction;
  const point = whole.length + source - target;
  let integer = point <= 0 ? '0' : digits.slice(0, point).padEnd(point, '0');
  integer = integer.replace(/^0+(?=\d)/, '');
  const decimal = (point <= 0 ? '0'.repeat(-point) + digits : digits.slice(point)).replace(
    /0+$/,
    '',
  );
  return decimal ? integer + '.' + decimal : integer;
}
