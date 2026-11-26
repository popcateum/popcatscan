const names: Record<number, string> = {
  0x20: 'KECCAK256',
  0xf0: 'CREATE',
  0xf1: 'CALL',
  0xf2: 'CALLCODE',
  0xf3: 'RETURN',
  0xf4: 'DELEGATECALL',
  0xf5: 'CREATE2',
  0xfa: 'STATICCALL',
  0xfd: 'REVERT',
  0xfe: 'INVALID',
  0xff: 'SELFDESTRUCT',
};
for (const [base, group] of [
  [0, 'STOP ADD MUL SUB DIV SDIV MOD SMOD ADDMOD MULMOD EXP SIGNEXTEND'],
  [0x10, 'LT GT SLT SGT EQ ISZERO AND OR XOR NOT BYTE SHL SHR SAR CLZ'],
  [
    0x30,
    'ADDRESS BALANCE ORIGIN CALLER CALLVALUE CALLDATALOAD CALLDATASIZE CALLDATACOPY CODESIZE CODECOPY GASPRICE EXTCODESIZE EXTCODECOPY RETURNDATASIZE RETURNDATACOPY EXTCODEHASH',
  ],
  [
    0x40,
    'BLOCKHASH COINBASE TIMESTAMP NUMBER DIFFICULTY/PREVRANDAO GASLIMIT CHAINID SELFBALANCE BASEFEE BLOBHASH BLOBBASEFEE',
  ],
  [
    0x50,
    'POP MLOAD MSTORE MSTORE8 SLOAD SSTORE JUMP JUMPI PC MSIZE GAS JUMPDEST TLOAD TSTORE MCOPY PUSH0',
  ],
] as const)
  group.split(' ').forEach((name, i) => (names[base + i] = name));
for (let n = 1; n <= 32; n++) names[0x5f + n] = 'PUSH' + n;
for (let n = 1; n <= 16; n++) {
  names[0x7f + n] = 'DUP' + n;
  names[0x8f + n] = 'SWAP' + n;
}
for (let n = 0; n <= 4; n++) names[0xa0 + n] = 'LOG' + n;

export function disassemble(input: string) {
  const code = input.trim().replace(/^0x/i, '');
  if (!code || code.length > 262144 || !/^(?:[0-9a-f]{2})+$/i.test(code))
    throw new Error('Enter hexadecimal bytecode with complete bytes, up to 128 KiB.');
  const rows: string[] = [];
  for (let offset = 0; offset < code.length;) {
    const pc = offset / 2,
      op = parseInt(code.slice(offset, offset + 2), 16);
    offset += 2;
    const count = op >= 0x60 && op <= 0x7f ? op - 0x5f : 0;
    const immediate = code.slice(offset, offset + count * 2);
    rows.push(
      pc.toString(16).padStart(4, '0') +
        '  ' +
        (names[op] ?? 'UNKNOWN (0x' + op.toString(16) + ')') +
        (count ? ' 0x' + immediate.padEnd(count * 2, '0') : '') +
        (immediate.length < count * 2 ? '  (zero-padded at end of code)' : ''),
    );
    offset += count * 2;
  }
  return rows.join('\n');
}
