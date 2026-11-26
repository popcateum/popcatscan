use alloy_primitives::keccak256;
use reqwest::Url;
use serde::Deserialize;

use super::logo::{self, Logo};
use crate::api::{ApiError, Result, normalize_hex};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Draft {
    pub wallet: String,
    website: Option<String>,
    description: Option<String>,
    logo_png_base64: Option<String>,
    logo_webp_base64: Option<String>,
    creation_tx_hash: Option<String>,
}

pub(super) struct Profile {
    pub wallet: String,
    pub website: Option<String>,
    pub description: Option<String>,
    pub logo: Option<Logo>,
    pub creation_tx_hash: Option<String>,
}

fn trimmed(value: Option<String>) -> Option<String> {
    value.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

impl Draft {
    pub async fn validate(self) -> Result<Profile> {
        let wallet = normalize_hex(&self.wallet, 40)?;
        let creation_tx_hash = trimmed(self.creation_tx_hash)
            .as_deref()
            .map(|raw| normalize_hex(raw, 64))
            .transpose()?;
        let website = trimmed(self.website);
        if let Some(ref site) = website {
            let url = Url::parse(site).ok();
            if site.len() > 512
                || site.chars().any(char::is_control)
                || !url.is_some_and(|u| {
                    u.scheme() == "https"
                        && u.host().is_some()
                        && u.username().is_empty()
                        && u.password().is_none()
                })
            {
                return Err(ApiError::BadRequest(
                    "Enter an HTTPS website without embedded credentials.",
                ));
            }
        }
        let description = trimmed(self.description);
        if description.as_ref().is_some_and(|s| {
            s.chars().count() > 1000 || s.chars().any(|c| c.is_control() && c != '\n')
        }) {
            return Err(ApiError::BadRequest(
                "Use a description of up to 1,000 characters.",
            ));
        }
        let logo = logo::prepare(self.logo_webp_base64, self.logo_png_base64).await?;
        if website.is_none() && description.is_none() && logo.is_none() {
            return Err(ApiError::BadRequest(
                "Provide a website, description or project logo.",
            ));
        }
        Ok(Profile {
            wallet,
            website,
            description,
            logo,
            creation_tx_hash,
        })
    }
}

impl Profile {
    pub fn digest(&self) -> String {
        let logo_hash = self.logo.as_ref().map(|logo| logo.signed_hash);
        let fields = (
            &self.website,
            &self.description,
            logo_hash,
            &self.creation_tx_hash,
        );
        keccak256(serde_json::to_vec(&fields).expect("profile strings serialize")).to_string()
    }
}
