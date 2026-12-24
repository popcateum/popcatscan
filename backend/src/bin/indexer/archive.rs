//! Read finalized geth freezer headers without opening or locking the node's database.
//! Each batch is authenticated against the RPC canonical hash and its RLP parent chain.
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

use alloy_primitives::{Address, B256, Bytes, U64, U256, b256, keccak256};
use alloy_rlp::Header;
use anyhow::{Context, Result, ensure};
use futures_util::{StreamExt, TryStreamExt, stream};
use snap::raw::{Decoder, decompress_len};

use crate::rpc::{Node, Receipt, RpcBlock, Uncle};

const EMPTY_TRIE: B256 = b256!("56e81f171bcc55a6ff8345e692c0f86e5b48e01b996cadc001622fb5e363b421");
const EMPTY_UNCLES: B256 =
    b256!("1dcc4de8dec75d7aab85b567b6ccd41ad312451b948a7413f0a142fd40d49347");
const MAX_BATCH: usize = 8192;
const MAX_HEADER_BYTES: usize = 1024 * 1024;

pub struct Archive {
    path: PathBuf,
    count: i64,
}

impl Archive {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let mut count = i64::MAX;
        for name in ["headers", "bodies"] {
            let mut index = File::open(path.join(format!("{name}.cidx")))?;
            let mut first = [0; 6];
            index.read_exact(&mut first)?;
            ensure!(first == [0; 6], "archive does not start at genesis");
            let entries = index.metadata()?.len() / 6;
            count = count.min(i64::try_from(entries)? - 1);
        }
        ensure!(count > 0, "archive has no complete headers");
        Ok(Self { path, count })
    }

    pub async fn history_batch(
        &self,
        node: &Node,
        start: i64,
        end: i64,
    ) -> Result<Vec<(RpcBlock, Vec<Receipt>)>> {
        ensure!(
            start >= 0 && end >= start && end - start < MAX_BATCH as i64,
            "invalid archive batch bounds"
        );
        ensure!(
            end < self.count,
            "requested height is outside the frozen range"
        );
        let path = self.path.clone();
        let local =
            tokio::task::spawn_blocking(move || archive_blocks(&path, start, end)).await??;
        stream::iter(local)
            .map(|(block, needs_rpc)| async move {
                if !needs_rpc {
                    return Ok((block, Vec::new()));
                }
                let full = node.block(block.number).await?;
                ensure!(
                    full.hash.eq_ignore_ascii_case(&block.hash),
                    "history changed while resolving archived body"
                );
                let receipts = node.receipts(&full).await?;
                Ok((full, receipts))
            })
            .buffered(8)
            .try_collect()
            .await
    }
}

// A freezer index stores the end of each item as a big-endian (file number, offset)
// pair. An item that rolls over begins at offset zero in its new data file.
fn compressed_rows(path: &Path, name: &str, start: i64, count: usize) -> Result<Vec<Bytes>> {
    let mut index = File::open(path.join(format!("{name}.cidx")))?;
    index.seek(SeekFrom::Start(start as u64 * 6))?;
    let mut raw = vec![0; (count + 1) * 6];
    index.read_exact(&mut raw)?;
    let ends: Vec<_> = raw
        .chunks_exact(6)
        .map(|entry| {
            (
                u16::from_be_bytes([entry[0], entry[1]]),
                u32::from_be_bytes([entry[2], entry[3], entry[4], entry[5]]),
            )
        })
        .collect();
    let mut rows = Vec::with_capacity(count);
    let mut i = 1;
    while i < ends.len() {
        let file_number = ends[i].0;
        let start_offset = if ends[i - 1].0 == file_number {
            ends[i - 1].1
        } else {
            0
        };
        let mut j = i + 1;
        while j < ends.len() && ends[j].0 == file_number {
            j += 1;
        }
        let length = ends[j - 1]
            .1
            .checked_sub(start_offset)
            .context("invalid freezer index offsets")? as usize;
        ensure!(
            length <= 128 * 1024 * 1024,
            "archive segment exceeds batch limit"
        );
        let mut compressed = vec![0; length];
        let mut file = File::open(path.join(format!("{name}.{file_number:04}.cdat")))?;
        file.seek(SeekFrom::Start(start_offset as u64))?;
        file.read_exact(&mut compressed)?;
        let compressed = Bytes::from(compressed);
        let mut lo = 0;
        for &(_, offset) in &ends[i..j] {
            let hi = offset
                .checked_sub(start_offset)
                .context("invalid archive record offset")? as usize;
            ensure!(hi > lo && hi <= length, "invalid archive record length");
            rows.push(compressed.slice(lo..hi));
            lo = hi;
        }
        i = j;
    }
    Ok(rows)
}

fn decompress(input: &[u8], limit: usize) -> Result<Vec<u8>> {
    ensure!(decompress_len(input)? <= limit, "oversized archive record");
    Ok(Decoder::new().decompress_vec(input)?)
}

fn header_fields(raw: &[u8]) -> Result<Vec<&[u8]>> {
    let mut input = raw;
    let mut list = Header::decode_bytes(&mut input, true)?;
    ensure!(input.is_empty(), "trailing RLP bytes");
    let mut fields = Vec::with_capacity(23);
    while !list.is_empty() {
        ensure!(fields.len() < 23, "unsupported header format");
        fields.push(Header::decode_bytes(&mut list, false)?);
    }
    ensure!(fields.len() >= 15, "incomplete header");
    Ok(fields)
}

fn uint(bytes: &[u8]) -> Result<u64> {
    ensure!(
        bytes.len() <= 8 && bytes.first() != Some(&0),
        "invalid uint64 in header"
    );
    let mut word = [0; 8];
    word[8 - bytes.len()..].copy_from_slice(bytes);
    Ok(u64::from_be_bytes(word))
}

fn hash(bytes: &[u8]) -> Result<B256> {
    Ok(B256::from(<[u8; 32]>::try_from(bytes)?))
}

fn miner(bytes: &[u8]) -> Result<Address> {
    Ok(Address::from(<[u8; 20]>::try_from(bytes)?))
}

fn archived_uncles(body: &[u8], expected: B256) -> Result<Vec<Uncle>> {
    let body = decompress(body, 8 * 1024 * 1024)?;
    let mut source = body.as_slice();
    let mut fields = Header::decode_bytes(&mut source, true)?;
    ensure!(source.is_empty(), "trailing body bytes");
    ensure!(
        Header::decode_bytes(&mut fields, true)?.is_empty(),
        "unexpected archived transactions"
    );
    let remaining = fields;
    let mut uncles = Header::decode_bytes(&mut fields, true)?;
    ensure!(
        keccak256(&remaining[..remaining.len() - fields.len()]) == expected,
        "uncle list hash mismatch"
    );
    let mut headers = Vec::new();
    while !uncles.is_empty() {
        let before = uncles;
        Header::decode_bytes(&mut uncles, true)?;
        let uncle = &before[..before.len() - uncles.len()];
        let fields = header_fields(uncle)?;
        headers.push(Uncle {
            hash: keccak256(uncle),
            number: U64::from(uint(fields[8])?),
            miner: miner(fields[2])?,
            timestamp: U64::from(uint(fields[11])?),
        });
    }
    Ok(headers)
}

fn archive_blocks(path: &Path, start: i64, end: i64) -> Result<Vec<(RpcBlock, bool)>> {
    let count = usize::try_from(end - start + 1)?;
    let headers = compressed_rows(path, "headers", start, count)?;
    let bodies = compressed_rows(path, "bodies", start, count)?;
    let mut blocks = Vec::with_capacity(count);
    let mut previous = None;
    for (i, (header, body)) in headers.into_iter().zip(bodies).enumerate() {
        let header = decompress(&header, MAX_HEADER_BYTES)?;
        let block_hash = keccak256(&header);
        let fields = header_fields(&header)?;
        let parent = hash(fields[0])?;
        let height = i64::try_from(uint(fields[8])?)?;
        ensure!(
            height == start + i as i64 && previous.is_none_or(|h| h == parent),
            "discontinuous archive range"
        );
        previous = Some(block_hash);
        let withdrawals_root = fields.get(16).map(|v| hash(v)).transpose()?;
        let has_body = hash(fields[4])? != EMPTY_TRIE
            || hash(fields[5])? != EMPTY_TRIE
            || withdrawals_root.is_some_and(|root| root != EMPTY_TRIE);
        let uncle_root = hash(fields[1])?;
        let uncles = if !has_body && uncle_root != EMPTY_UNCLES {
            archived_uncles(&body, uncle_root)?
        } else {
            Vec::new()
        };
        let base_fee = fields
            .get(15)
            .map(|v| {
                ensure!(v.len() <= 32, "invalid base fee");
                Ok::<_, anyhow::Error>(U256::from_be_slice(v).to_string())
            })
            .transpose()?;
        let block = RpcBlock {
            number: height,
            hash: block_hash.to_string(),
            parent_hash: parent.to_string(),
            timestamp: i64::try_from(uint(fields[11])?)?,
            miner: format!("{:#x}", miner(fields[2])?),
            gas_used: i64::try_from(uint(fields[10])?)?,
            gas_limit: i64::try_from(uint(fields[9])?)?,
            base_fee_per_gas: base_fee,
            transactions: Vec::new(),
            uncles: uncles.iter().map(|u| u.hash).collect(),
            uncle_headers: uncles.into_iter().map(Some).collect(),
            withdrawals: withdrawals_root.map(|_| Vec::new()),
            withdrawals_root,
            block_access_list_hash: fields.get(21).map(|v| hash(v)).transpose()?,
            slot_number: fields.get(22).map(|v| uint(v).map(U64::from)).transpose()?,
            blob_gas_used: fields.get(17).map(|v| uint(v).map(U64::from)).transpose()?,
        };
        blocks.push((block, has_body));
    }
    Ok(blocks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "requires a Popcateum freezer in HISTORY_ARCHIVE and the matching RPC_URL"]
    async fn historical_headers_bodies_and_uncles_match_rpc() -> Result<()> {
        let archive = Archive::open(std::env::var("HISTORY_ARCHIVE")?)?;
        let node = Node::new(&std::env::var("RPC_URL")?)?;
        for n in [0, 1, 103, 193, 85_034, 4_000_000, 8_905_810] {
            let mut batch = archive.history_batch(&node, n, n + 1).await?;
            let (block, receipts) = batch.remove(0);
            let live = node.block(n).await?;
            assert_eq!(block.hash, live.hash);
            assert_eq!(block.parent_hash, live.parent_hash);
            assert_eq!(block.timestamp, live.timestamp);
            assert!(block.miner.eq_ignore_ascii_case(&live.miner));
            assert_eq!(block.gas_limit, live.gas_limit);
            assert_eq!(block.gas_used, live.gas_used);
            assert_eq!(block.base_fee_per_gas, live.base_fee_per_gas);
            assert_eq!(block.withdrawals_root, live.withdrawals_root);
            assert_eq!(block.blob_gas_used, live.blob_gas_used);
            assert_eq!(block.slot_number, live.slot_number);
            assert_eq!(block.block_access_list_hash, live.block_access_list_hash);
            assert_eq!(block.uncles, live.uncles);
            for (a, b) in block.uncle_headers.iter().zip(&live.uncle_headers) {
                let (a, b) = (a.as_ref().unwrap(), b.as_ref().unwrap());
                assert_eq!(
                    (a.hash, a.miner, a.number, a.timestamp),
                    (b.hash, b.miner, b.number, b.timestamp)
                );
            }
            assert_eq!(block.transactions.len(), live.transactions.len());
            assert_eq!(receipts.len(), live.transactions.len());
        }
        Ok(())
    }
}
