import { decodeRlp, keccak256 } from 'ethers';

// The execution header commits to the complete RLP bytes, not the decoded JSON.
export function verifiedAccounts(rlp: string, expected: string) {
  if (typeof rlp !== 'string' || rlp.length > 16 * 1024 * 1024 || keccak256(rlp) !== expected.toLowerCase())
    throw new Error('Access list hash mismatch');
  const accounts = decodeRlp(rlp);
  if (!Array.isArray(accounts)) throw new Error('Invalid access list');
  return accounts.map((entry) => {
    if (
      !Array.isArray(entry) ||
      entry.length !== 6 ||
      typeof entry[0] !== 'string' ||
      !/^0x[0-9a-f]{40}$/i.test(entry[0]) ||
      !entry.slice(1).every(Array.isArray)
    )
      throw new Error('Invalid account access');
    const [address, writes, reads, balances, nonces, code] = entry;
    return { address, writes, reads, balances, nonces, code };
  });
}
