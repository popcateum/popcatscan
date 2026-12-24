import assert from 'node:assert/strict';
import test from 'node:test';
import { systemAddress, systemSearch } from '../src/lib/protocol-address.ts';

test('the EIP-7708 emitter appears as an address even in the token search', () => {
  for (const filter of ['token', 'all', 'address']) {
    for (const input of [systemAddress, systemAddress.toUpperCase(), '0xffffffff', ' EIP-7708 ', 'SYSTEM_ADDRESS', 'Protocol system address']) {
      const result = systemSearch(input, filter, 1213);
      assert.equal(result.href, '/address/' + systemAddress);
      assert.equal(result.name, 'Protocol system address');
      assert.match(result.detail, /EIP-7708/);
    }
  }
});

test('other chains, unrelated filters and other hex identifiers keep their normal lookup', () => {
  for (const network of [1, undefined]) assert.equal(systemSearch(systemAddress, 'all', network), null);
  for (const filter of ['tx', 'block']) assert.equal(systemSearch(systemAddress, filter, 1213), null);
  for (const input of ['0xff', '0x' + 'f'.repeat(40), systemAddress + '0'.repeat(24), 'systematic']) {
    assert.equal(systemSearch(input, 'token', 1213), null);
  }
});
