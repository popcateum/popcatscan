import assert from 'node:assert/strict';
import test from 'node:test';
import { encodeRlp, keccak256 } from 'ethers';
import { verifiedAccounts } from '../src/lib/server/access-list.ts';

test('only matching EIP-7928 lists are exposed', () => {
  const address = '0x' + '12'.repeat(20);
  const encoded = encodeRlp([[address, [], ['0x01'], [['0x01', '0x42']], [], []]]);
  const [row] = verifiedAccounts(encoded, keccak256(encoded));
  assert.equal(row.address, address);
  assert.deepEqual(row.reads, ['0x01']);
  assert.deepEqual(row.balances, [['0x01', '0x42']]);
  assert.throws(() => verifiedAccounts(encoded, keccak256('0xc0')));
  const bad = encodeRlp([[address]]);
  assert.throws(() => verifiedAccounts(bad, keccak256(bad)));
});
