pub mod operations_runtime;

use alloy_sol_types::{SolType, sol_data};
use anyhow::Context;
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

pub async fn connect(database_url: &str) -> anyhow::Result<PgPool> {
    let mut options: PgConnectOptions = database_url.parse().context("invalid DATABASE_URL")?;
    if let Some(path) = std::env::var_os("DATABASE_PASSWORD_FILE") {
        let password = std::fs::read_to_string(path).context("read database password file")?;
        options = options.password(password.trim_end());
    }
    PgPoolOptions::new()
        .max_connections(10)
        .connect_with(options)
        .await
        .context("connect to PostgreSQL")
}

/// Decodes the optional name or symbol returned by a token contract.
pub fn decode_label(data: &[u8]) -> Option<String> {
    if data.len() > 4096 {
        return None;
    }
    // A few early ERC-20 implementations return bytes32 rather than string.
    let label = if data.len() == 32 {
        let n = data.iter().position(|b| *b == 0).unwrap_or(32);
        if data[n..].iter().any(|b| *b != 0) {
            return None;
        }
        std::str::from_utf8(&data[..n]).ok()?.to_owned()
    } else {
        sol_data::String::abi_decode_validate(data).ok()?
    };
    let label = label.trim();
    (!label.is_empty() && label.len() <= 512 && !label.chars().any(char::is_control))
        .then(|| label.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_accepts_dynamic_and_bytes32_names() {
        let raw = sol_data::String::abi_encode("테스트");
        assert_eq!(decode_label(&raw).as_deref(), Some("테스트"));
        let mut word = [0; 32];
        word[..3].copy_from_slice(b"POP");
        assert_eq!(decode_label(&word).as_deref(), Some("POP"));
        word[31] = 0xff;
        assert!(decode_label(&word).is_none());
    }
}
