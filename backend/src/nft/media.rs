use std::{
    io::Cursor,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    time::Duration,
};

use base64::{Engine, engine::general_purpose::STANDARD};
use image::{ImageFormat, ImageReader, Limits};
use percent_encoding::percent_decode_str;
use reqwest::{Client, Url, redirect::Policy};
use serde_json::{Value, json};

type MediaResult<T> = Result<T, &'static str>;
const JSON_LIMIT: usize = 512 * 1024;
const ART_LIMIT: usize = 8 * 1024 * 1024;
const GATEWAYS: [&str; 2] = [
    "https://gateway.pinata.cloud/ipfs/",
    "https://ipfs.filebase.io/ipfs/",
];

fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_documentation()
        || a == 0
        || a >= 224
        || (a == 100 && (64..128).contains(&b))
        || (a == 192 && ((b == 0 && c == 0) || (b == 88 && c == 99)))
        || (a == 198 && (b == 18 || b == 19)))
}

fn public_v6(ip: Ipv6Addr) -> bool {
    let [a, b, ..] = ip.segments();
    (a & 0xe000) == 0x2000
        && a != 0x2002
        && !(a == 0x2001 && (b < 0x200 || b == 0xdb8))
        && !(a == 0x3fff && b < 0x1000)
}

fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => public_v4(ip),
        IpAddr::V6(ip) => public_v6(ip),
    }
}

fn https_url(url: &Url) -> MediaResult<&str> {
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port_or_known_default() != Some(443)
    {
        return Err("A public HTTPS or IPFS URL is required.");
    }
    url.host_str().ok_or("The URL has no host.")
}

async fn fetch_https(mut url: Url, limit: usize) -> MediaResult<Vec<u8>> {
    for hop in 0..=2 {
        let host = https_url(&url)?;
        let host = host.trim_start_matches('[').trim_end_matches(']');
        let addrs: Vec<_> = tokio::net::lookup_host((host, 443))
            .await
            .map_err(|_| "The metadata host could not be resolved.")?
            .collect();
        if addrs.is_empty() || addrs.iter().any(|a| !public_ip(a.ip())) {
            return Err("The metadata host must resolve to a public address.");
        }
        // Pin all checked addresses through TLS connection establishment, including after redirects.
        let client = Client::builder()
            .no_proxy()
            .redirect(Policy::none())
            .resolve_to_addrs(host, &addrs)
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|_| "The media connection could not be opened.")?;
        let mut res = client
            .get(url.clone())
            .send()
            .await
            .map_err(|_| "The media host did not respond.")?;
        if res.status().is_redirection() {
            if hop == 2 {
                break;
            }
            let location = res
                .headers()
                .get("location")
                .and_then(|h| h.to_str().ok())
                .ok_or("Invalid media redirect.")?;
            url = url.join(location).map_err(|_| "Invalid media redirect.")?;
            continue;
        }
        if !res.status().is_success() {
            return Err("The media host did not return the requested file.");
        }
        if res.content_length().is_some_and(|n| n > limit as u64) {
            return Err("The remote file is too large.");
        }
        let mut buf = Vec::new();
        while let Some(chunk) = res
            .chunk()
            .await
            .map_err(|_| "The remote file could not be read.")?
        {
            if buf.len().saturating_add(chunk.len()) > limit {
                return Err("The remote file is too large.");
            }
            buf.extend_from_slice(&chunk);
        }
        return Ok(buf);
    }
    Err("Too many media redirects.")
}

fn inline(uri: &str, limit: usize, is_json: bool) -> MediaResult<Vec<u8>> {
    let (params, raw) = uri
        .strip_prefix("data:")
        .and_then(|s| s.split_once(','))
        .ok_or("Invalid inline data.")?;
    let mut params = params.split(';');
    let mime = params.next().unwrap_or("").to_ascii_lowercase();
    if (is_json && mime != "application/json")
        || (!is_json
            && !matches!(
                mime.as_str(),
                "image/png" | "image/jpeg" | "image/webp" | "image/gif"
            ))
    {
        return Err("Unsupported inline media type.");
    }
    if raw.len() > limit * 4 {
        return Err("The inline file is too large.");
    }
    let decoded = percent_decode_str(raw).collect::<Vec<_>>();
    let bytes = if params.any(|p| p.eq_ignore_ascii_case("base64")) {
        STANDARD
            .decode(decoded)
            .map_err(|_| "Invalid base64 content.")?
    } else {
        decoded
    };
    if bytes.len() > limit {
        return Err("The inline file is too large.");
    }
    Ok(bytes)
}

async fn resource(uri: &str, limit: usize, is_json: bool) -> MediaResult<Vec<u8>> {
    if uri.starts_with("data:") {
        return inline(uri, limit, is_json);
    }
    if let Some(path) = uri.strip_prefix("ipfs://") {
        let path = path.strip_prefix("ipfs/").unwrap_or(path);
        let cid = path.split('/').next().unwrap_or("");
        if !(20..=128).contains(&cid.len())
            || !cid.bytes().all(|c| c.is_ascii_alphanumeric())
            || path.contains('\\')
            || path.contains(['?', '#'])
            || path.split('/').any(|s| {
                matches!(
                    percent_decode_str(s).decode_utf8_lossy().as_ref(),
                    "." | ".."
                )
            })
        {
            return Err("Invalid IPFS content path.");
        }
        for gateway in GATEWAYS {
            let url = Url::parse(&format!("{gateway}{path}")).map_err(|_| "Invalid IPFS URL.")?;
            if let Ok(Ok(bytes)) =
                tokio::time::timeout(Duration::from_secs(10), fetch_https(url, limit)).await
            {
                // Some gateways return HTTP 200 with a branded HTML error page.
                let expected = if is_json {
                    serde_json::from_slice::<Value>(&bytes).is_ok_and(|v| v.is_object())
                } else {
                    image::guess_format(&bytes).is_ok()
                };
                if expected {
                    return Ok(bytes);
                }
            }
        }
        return Err("The IPFS gateways could not retrieve this file.");
    }
    fetch_https(Url::parse(uri).map_err(|_| "Invalid metadata URL.")?, limit).await
}

fn label(val: &Value, max: usize) -> Option<String> {
    val.as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(max).collect())
}

pub(super) async fn metadata(
    uri: &str,
    template_id: Option<&str>,
) -> MediaResult<(Value, Option<String>)> {
    let raw = resource(uri, JSON_LIMIT, true).await?;
    let value: Value =
        serde_json::from_slice(&raw).map_err(|_| "The metadata file is not valid JSON.")?;
    if !value.is_object() {
        return Err("The metadata must be a JSON object.");
    }
    let mut traits = Vec::new();
    if let Some(attrs) = value["attributes"].as_array() {
        for a in attrs.iter().take(128) {
            let Some(name) = label(&a["trait_type"], 120) else {
                continue;
            };
            let val = &a["value"];
            let display = if val.is_number() || val.is_boolean() {
                Some(val.to_string())
            } else {
                label(val, 512)
            };
            if let Some(display) = display {
                traits.push(json!({"name":name, "value":display}));
            }
        }
    }
    let image = value["image"]
        .as_str()
        .or_else(|| value["image_url"].as_str())
        .filter(|s| !s.is_empty());
    let image = image.map(|s| {
        let s = template_id
            .map(|id| s.replace("{id}", id))
            .unwrap_or_else(|| s.to_owned());
        if Url::parse(&s).is_ok() {
            return s;
        }
        Url::parse(uri)
            .and_then(|u| u.join(&s))
            .map(|u| u.to_string())
            .unwrap_or(s)
    });
    Ok((
        json!({"name":label(&value["name"],256), "description":label(&value["description"],4096), "attributes":traits}),
        image,
    ))
}

pub(super) async fn thumbnail(uri: &str) -> MediaResult<Vec<u8>> {
    let bytes = resource(uri, ART_LIMIT, false).await?;
    tokio::task::spawn_blocking(move || raster(&bytes))
        .await
        .map_err(|_| "Image decoding failed.")?
}

fn raster(bytes: &[u8]) -> MediaResult<Vec<u8>> {
    let format = image::guess_format(bytes).map_err(|_| "The artwork format is not supported.")?;
    if !matches!(
        format,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif | ImageFormat::WebP
    ) {
        return Err("The artwork format is not supported.");
    }
    let reader = || ImageReader::with_format(Cursor::new(bytes), format);
    let (w, h) = reader().into_dimensions().map_err(|_| "Invalid artwork.")?;
    if w == 0 || h == 0 || w.max(h) > 8192 || u64::from(w) * u64::from(h) > 16_000_000 {
        return Err("The artwork dimensions are too large.");
    }
    let mut limits = Limits::default();
    limits.max_alloc = Some(96 * 1024 * 1024);
    let mut decoder = reader();
    decoder.limits(limits);
    let image = decoder
        .decode()
        .map_err(|_| "The artwork could not be decoded.")?;
    let image = if w.max(h) > 512 {
        image.thumbnail(512, 512)
    } else {
        image
    };
    let mut out = Cursor::new(Vec::new());
    image
        .write_to(&mut out, ImageFormat::Png)
        .map_err(|_| "The thumbnail could not be saved.")?;
    Ok(out.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_nonpublic_rebinding_targets_and_inline_active_content() {
        for ip in [
            "127.1.2.3",
            "0.0.0.0",
            "192.168.0.81",
            "100.64.4.5",
            "169.254.169.254",
            "224.0.0.1",
            "::1",
            "::ffff:127.0.0.1",
            "64:ff9b::7f00:1",
            "2002:7f00::1",
            "fc00::1",
        ] {
            assert!(!public_ip(ip.parse().unwrap()), "{ip}");
        }
        assert!(https_url(&Url::parse("https://example.org:9443/image").unwrap()).is_err());
        assert!(inline("data:text/html,hello", 32, true).is_err());
        assert!(raster(b"<svg/>").is_err());
    }
    #[tokio::test]
    async fn on_chain_json_and_thumbnail_round_trip() {
        let (meta,uri)=metadata("data:application/json,%7B%22name%22:%22On-chain%22,%22image%22:%22ipfs://bafyabc/%7Bid%7D%22,%22attributes%22:[%7B%22trait_type%22:%22Level%22,%22value%22:2%7D]%7D",Some("001f")).await.unwrap();
        assert_eq!(meta["name"], "On-chain");
        assert_eq!(meta["attributes"][0]["value"], "2");
        assert_eq!(uri.as_deref(), Some("ipfs://bafyabc/001f"));
        let mut source = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(700, 350)
            .write_to(&mut source, ImageFormat::Png)
            .unwrap();
        let png = raster(source.get_ref()).unwrap();
        assert_eq!(
            ImageReader::with_format(Cursor::new(png), ImageFormat::Png)
                .into_dimensions()
                .unwrap(),
            (512, 256)
        );
    }
}
