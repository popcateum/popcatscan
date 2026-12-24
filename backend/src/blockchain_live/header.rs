use super::*;

// Look up a height from the indexed hash, then require the node's current canonical
// block at that height to match before exposing any supplemental header fields.
pub(super) async fn get_header(
    State(cfg): State<Config>,
    Path(raw): Path<String>,
) -> Result<Json<Option<Value>>> {
    let hash = normalize_hex(&raw, 64)?;
    let (height, live): (i64, bool) = sqlx::query_as(
        "SELECT number,
            EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live') AND
            EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value=$2)
         FROM blocks WHERE hash=$1",
    )
    .bind(&hash)
    .bind(cfg.chain_id.to_string())
    .fetch_optional(&cfg.db)
    .await?
    .ok_or(ApiError::Missing)?;
    let Some(node) = NODE.as_ref().filter(|_| live) else {
        return Ok(Json(None));
    };
    let Ok(_slot) = node.slots.try_acquire() else {
        return Ok(Json(None));
    };
    let read = async {
        node.check_chain(cfg.chain_id).await?;
        let block = node
            .rpc(
                "eth_getBlockByNumber",
                json!([format!("0x{height:x}"), false]),
            )
            .await?;
        header_fields(&block, height, &hash)
    };
    Ok(Json(
        tokio::time::timeout(Duration::from_secs(2), read)
            .await
            .ok()
            .and_then(std::result::Result::ok),
    ))
}

fn header_fields(block: &Value, height: i64, hash: &str) -> Read<Value> {
    if hex_i64(&block["number"])? != height || hex_id(&block["hash"], 64)? != hash {
        return Err(ReadError::Unavailable);
    }
    let extra = block["extraData"]
        .as_str()
        .and_then(|s| s.strip_prefix("0x"))
        .filter(|s| {
            s.len() <= 65536
                && s.len().is_multiple_of(2)
                && s.bytes().all(|b| b.is_ascii_hexdigit())
        })
        .map(|s| format!("0x{s}"));
    Ok(json!({
        "slotNumber": decimal(&block["slotNumber"]).ok(),
        "blockAccessListHash": hex_id(&block["blockAccessListHash"],64).ok(),
        "size": decimal(&block["size"]).ok(), "difficulty": decimal(&block["difficulty"]).ok(),
        "totalDifficulty": decimal(&block["totalDifficulty"]).ok(), "extraData": extra,
        "nonce": hex_id(&block["nonce"],16).ok(), "stateRoot": hex_id(&block["stateRoot"],64).ok(),
        "receiptsRoot": hex_id(&block["receiptsRoot"],64).ok(), "transactionsRoot": hex_id(&block["transactionsRoot"],64).ok(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn binds_header_to_canonical_height_and_hash_and_preserves_unknown_fields() {
        let hash = format!("0x{}", "ab".repeat(32));
        let block = json!({"number":"0x0","hash":hash,"size":"0x21c","extraData":"0xab","nonce":"0x0000000000000042"});
        let header = header_fields(&block, 0, &hash).unwrap();
        assert_eq!(header["size"], "540");
        assert_eq!(header["nonce"], "0x0000000000000042");
        assert!(header["difficulty"].is_null());
        assert!(header["slotNumber"].is_null());
        let mut next = block.clone();
        next["slotNumber"] = json!("0x582fd");
        next["blockAccessListHash"] = json!(hash);
        let fields = header_fields(&next, 0, &hash).unwrap();
        assert_eq!(fields["slotNumber"], "361213");
        assert_eq!(fields["blockAccessListHash"], hash);
        assert!(header_fields(&block, 1, &hash).is_err());
        assert!(header_fields(&block, 0, &format!("0x{}", "cd".repeat(32))).is_err());
    }
}
