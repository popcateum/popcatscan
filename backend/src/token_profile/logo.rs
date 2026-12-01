use std::io::Cursor;

use alloy_primitives::{B256, keccak256};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::{ImageDecoder, ImageFormat, ImageReader, codecs::webp::WebPDecoder};
use sqlx::PgPool;
use tokio::sync::Semaphore;

use crate::api::{ApiError, Result};

const MAX_UPLOAD: usize = 128 * 1024;
const BAD_WEBP: &str =
    "The prepared logo must be a valid static square WebP up to 512 pixels and 128 KiB.";
const BAD_PNG: &str = "Invalid legacy PNG logo. Choose an image using the upload form.";
static DECODERS: Semaphore = Semaphore::const_new(3);

pub(super) struct Logo {
    pub webp: Vec<u8>,
    pub signed_hash: B256,
}

pub(super) async fn prepare(webp: Option<String>, png: Option<String>) -> Result<Option<Logo>> {
    let (encoded, legacy) = match (webp, png) {
        (None, None) => return Ok(None),
        (Some(s), None) => (s, false),
        (None, Some(s)) => (s, true),
        (Some(_), Some(_)) => {
            return Err(ApiError::BadRequest("Submit one logo per profile update."));
        }
    };
    let invalid = if legacy { BAD_PNG } else { BAD_WEBP };
    if encoded.len() > MAX_UPLOAD.div_ceil(3) * 4 {
        return Err(ApiError::BadRequest(invalid));
    }
    let raw = STANDARD
        .decode(encoded)
        .map_err(|_| ApiError::BadRequest(invalid))?;
    if raw.len() > MAX_UPLOAD {
        return Err(ApiError::BadRequest(invalid));
    }
    let slot = DECODERS
        .try_acquire()
        .map_err(|_| ApiError::BadRequest("Logo processing is busy. Try again shortly."))?;
    tokio::task::spawn_blocking(move || {
        let _slot = slot;
        let logo = if legacy {
            // In-flight challenges from the PNG-only client sign this exact encoding.
            let clean = signed_png(&raw)?;
            Logo {
                signed_hash: keccak256(&clean),
                webp: png_to_webp(&clean)?,
            }
        } else {
            Logo {
                signed_hash: keccak256(&raw),
                webp: static_webp(&raw).ok_or(ApiError::BadRequest(BAD_WEBP))?,
            }
        };
        Ok(Some(logo))
    })
    .await
    .map_err(|_| ApiError::BadRequest(invalid))?
}

fn riff(body: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(body.len() + 12);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(4 + body.len() as u32).to_le_bytes());
    bytes.extend_from_slice(b"WEBP");
    bytes.extend_from_slice(body);
    bytes
}

// Preserve the browser's compressed pixels without a second lossy encode.
// Retain only a single image bitstream and optional transparency. Canvas
// encoders can emit an sRGB ICC profile even after all source metadata is gone.
pub(crate) fn static_webp(raw: &[u8]) -> Option<Vec<u8>> {
    if raw.get(..4)? != b"RIFF"
        || raw.get(8..12)? != b"WEBP"
        || u32::from_le_bytes(raw.get(4..8)?.try_into().ok()?) as usize != raw.len() - 8
    {
        return None;
    }
    let mut frame = None;
    let mut alpha = None;
    let mut chunks = &raw[12..];
    while !chunks.is_empty() {
        let size = u32::from_le_bytes(chunks.get(4..8)?.try_into().ok()?) as usize;
        let whole = chunks.get(..8usize.checked_add(size)?.checked_add(size % 2)?)?;
        match &whole[..4] {
            b"VP8 " | b"VP8L" => {
                if frame.replace(whole).is_some() {
                    return None;
                }
            }
            b"ALPH" => {
                if alpha.replace(whole).is_some() {
                    return None;
                }
            }
            b"ANIM" | b"ANMF" => return None,
            b"VP8X" if size != 10 || whole[8] & 2 != 0 => return None,
            _ => {}
        }
        chunks = &chunks[whole.len()..];
    }
    let frame = frame?;
    let simple = riff(frame);
    // Inspect the frame's own dimensions before decoding, independently of
    // the outer canvas header, which can claim a smaller image.
    let (w, h) = WebPDecoder::new(Cursor::new(&simple)).ok()?.dimensions();
    if !(1..=512).contains(&w) || w != h {
        return None;
    }
    let result = if let Some(alpha) = alpha {
        if &frame[..4] != b"VP8 " {
            return None;
        }
        let mut body = b"VP8X\x0a\0\0\0\x10\0\0\0".to_vec();
        body.extend_from_slice(&(w - 1).to_le_bytes()[..3]);
        body.extend_from_slice(&(h - 1).to_le_bytes()[..3]);
        body.extend_from_slice(alpha);
        body.extend_from_slice(frame);
        riff(&body)
    } else {
        simple
    };
    let decoder = WebPDecoder::new(Cursor::new(&result)).ok()?;
    let mut pixels = vec![0u8; decoder.total_bytes() as usize];
    decoder.read_image(&mut pixels).ok()?;
    Some(result)
}

fn signed_png(raw: &[u8]) -> Result<Vec<u8>> {
    let bad = || ApiError::BadRequest(BAD_PNG);
    let mut decoder =
        png::Decoder::new_with_limits(Cursor::new(raw), png::Limits { bytes: 8 << 20 });
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|_| bad())?;
    let info = reader.info();
    if !(32..=512).contains(&info.width)
        || info.width != info.height
        || info.animation_control.is_some()
    {
        return Err(bad());
    }
    let mut pixels = vec![0; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut pixels).map_err(|_| bad())?;
    reader.finish().map_err(|_| bad())?;
    let mut clean = Vec::new();
    let mut encoder = png::Encoder::new(&mut clean, frame.width, frame.height);
    encoder.set_color(frame.color_type);
    encoder.set_depth(frame.bit_depth);
    let mut writer = encoder.write_header().map_err(|_| bad())?;
    writer
        .write_image_data(&pixels[..frame.buffer_size()])
        .map_err(|_| bad())?;
    writer.finish().map_err(|_| bad())?;
    Ok(clean)
}

fn png_to_webp(png: &[u8]) -> Result<Vec<u8>> {
    let reader = || ImageReader::with_format(Cursor::new(png), ImageFormat::Png);
    let bad = || ApiError::BadRequest(BAD_PNG);
    let (w, h) = reader().into_dimensions().map_err(|_| bad())?;
    if !(32..=512).contains(&w) || w != h {
        return Err(bad());
    }
    let image = reader().decode().map_err(|_| bad())?;
    let mut out = Cursor::new(Vec::new());
    image
        .write_to(&mut out, ImageFormat::WebP)
        .map_err(|_| bad())?;
    Ok(out.into_inner())
}

pub(super) async fn backfill(db: &PgPool) -> anyhow::Result<()> {
    // Existing rows reference each other by submission ID. Only add a derived
    // image, keeping the signed message, original and approval history intact.
    let mut after = None::<String>;
    loop {
        let row: Option<(String, Vec<u8>)> = sqlx::query_as(
            "SELECT id::text,logo_png FROM token_profile_submissions
             WHERE logo_webp IS NULL AND logo_png IS NOT NULL AND ($1::text IS NULL OR id>$1::text::uuid)
             ORDER BY id LIMIT 1",
        ).bind(&after).fetch_optional(db).await?;
        let Some((id, png)) = row else {
            break;
        };
        let (webp, hash) =
            tokio::task::spawn_blocking(move || (png_to_webp(&png), keccak256(&png))).await?;
        match webp {
            Ok(bytes) => {
                sqlx::query("UPDATE token_profile_submissions SET logo_webp=$2,signed_logo_hash=$3 WHERE id=$1::text::uuid AND logo_webp IS NULL")
                    .bind(&id).bind(bytes).bind(hash.to_string()).execute(db).await?;
            }
            Err(_) => tracing::warn!(%id,"invalid historical token logo"),
        }
        after = Some(id);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, Rgba, RgbaImage};

    fn sample(w: u32, h: u32, format: ImageFormat) -> Vec<u8> {
        let image = DynamicImage::ImageRgba8(RgbaImage::from_pixel(w, h, Rgba([10, 20, 30, 123])));
        let mut out = Cursor::new(Vec::new());
        image.write_to(&mut out, format).unwrap();
        out.into_inner()
    }

    #[tokio::test]
    async fn preserves_pixels_and_signs_the_browser_webp() {
        // A 9x9 translucent Chromium canvas using separate ALPH and VP8 payloads.
        let canvas = STANDARD.decode("UklGRmoAAABXRUJQVlA4WAoAAAAQAAAACAAACAAAQUxQSBAAAAABB1DAiAgABOF/3EJE/9MBVlA4IDQAAADQAQCdASoJAAkAAMASJaACdLoB+AADsAD++Op//3T17T17T1/MH//Ifv5Md/Ifv/kFgAAA").unwrap();
        for input in [canvas, sample(32, 32, ImageFormat::WebP)] {
            let mut body = input[12..].to_vec();
            body.extend_from_slice(b"XMP \x08\0\0\0metadata");
            let with_meta = riff(&body);
            let logo = prepare(Some(STANDARD.encode(&with_meta)), None)
                .await
                .ok()
                .flatten()
                .unwrap();
            assert_eq!(logo.signed_hash, keccak256(with_meta));
            assert_eq!(logo.webp, input);
            let pixels = image::load_from_memory(&logo.webp).unwrap().to_rgba8();
            assert!(pixels.get_pixel(0, 0)[3] < 255);
        }
    }

    #[tokio::test]
    async fn legacy_png_challenges_keep_their_original_digest_and_clean_webp() {
        let mut png = sample(32, 32, ImageFormat::Png);
        let clean = signed_png(&png).ok().unwrap();
        png.extend_from_slice(b"trailing data");
        let logo = prepare(None, Some(STANDARD.encode(&png)))
            .await
            .ok()
            .flatten()
            .unwrap();
        assert_eq!(logo.signed_hash, keccak256(clean));
        assert_eq!(image::guess_format(&logo.webp).unwrap(), ImageFormat::WebP);
        assert_eq!(
            image::load_from_memory(&logo.webp)
                .unwrap()
                .to_rgba8()
                .get_pixel(0, 0)
                .0,
            [10, 20, 30, 123]
        );
        assert!(!logo.webp.windows(8).any(|v| v == b"trailing"));
        assert!(
            prepare(
                None,
                Some(STANDARD.encode(sample(16, 16, ImageFormat::Png)))
            )
            .await
            .is_err()
        );
    }

    #[tokio::test]
    async fn rejects_conflicting_oversized_animated_and_invalid_inputs() {
        let good = sample(32, 32, ImageFormat::WebP);
        let mut animated = good[12..].to_vec();
        animated.extend_from_slice(b"ANIM\x06\0\0\0\0\0\0\0\0\0");
        let mut truncated = good.clone();
        truncated.pop();
        for bad in [
            b"<svg></svg>".to_vec(),
            sample(513, 513, ImageFormat::WebP),
            sample(16, 32, ImageFormat::WebP),
            riff(&animated),
            truncated,
            vec![0; MAX_UPLOAD + 1],
        ] {
            assert!(prepare(Some(STANDARD.encode(bad)), None).await.is_err());
        }
        assert!(
            prepare(Some(STANDARD.encode(&good)), Some(STANDARD.encode(&good)))
                .await
                .is_err()
        );
        assert!(matches!(prepare(None, None).await, Ok(None)));
    }
}
