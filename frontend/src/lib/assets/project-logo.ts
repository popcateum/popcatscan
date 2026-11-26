import encoderUrl from '@jsquash/webp/codec/enc/webp_enc.wasm?url';
import simdEncoderUrl from '@jsquash/webp/codec/enc/webp_enc_simd.wasm?url';

export type ProjectLogo = { base64: string; side: number; bytes: number };
type Encode = typeof import('@jsquash/webp/encode.js').default;

const maxInput = 10 * 1024 * 1024;
const maxOutput = 128 * 1024;
let wasmEncoder: Promise<Encode> | undefined;

function fallbackEncoder() {
  return (wasmEncoder ??= import('@jsquash/webp/encode.js')
    .then(async ({ init, default: encode }) => {
      await init({
        locateFile: (name: string) => (name.includes('simd') ? simdEncoderUrl : encoderUrl),
      });
      return encode;
    })
    .catch((error) => {
      wasmEncoder = undefined;
      throw error;
    }));
}

function isSupported(header: Uint8Array) {
  const magic = String.fromCharCode(...header);
  return (
    magic.startsWith('\x89PNG\r\n\x1a\n') ||
    magic.startsWith('\xff\xd8\xff') ||
    magic.startsWith('GIF87a') ||
    magic.startsWith('GIF89a') ||
    (magic.startsWith('RIFF') && magic.slice(8, 12) === 'WEBP')
  );
}

export async function convertProjectLogo(file: File, signal: AbortSignal): Promise<ProjectLogo> {
  if (file.size > maxInput) throw new Error('Choose an image up to 10 MiB.');
  if (!isSupported(new Uint8Array(await file.slice(0, 12).arrayBuffer())))
    throw new Error('Choose a PNG, JPEG, GIF or WebP image.');
  signal.throwIfAborted();

  const image = new Image();
  const url = URL.createObjectURL(file);
  let cancelLoad: (() => void) | undefined;
  try {
    await new Promise<void>((resolve, reject) => {
      cancelLoad = () => reject(signal.reason);
      signal.addEventListener('abort', cancelLoad, { once: true });
      image.onload = () => resolve();
      image.onerror = () =>
        reject(new Error('This image could not be opened. Choose a different file.'));
      image.src = url;
    });
    const w = image.naturalWidth,
      h = image.naturalHeight;
    if (!w || !h || w * h > 64_000_000)
      throw new Error('Choose an image with at most 64 megapixels.');

    const canvas = document.createElement('canvas');
    const context = canvas.getContext('2d');
    if (!context) throw new Error('This browser could not prepare your image.');
    let side = Math.max(32, Math.min(512, Math.max(w, h)));
    let native = true;
    for (;;) {
      signal.throwIfAborted();
      canvas.width = canvas.height = side;
      const scale = side / Math.max(w, h);
      const width = Math.max(1, Math.round(w * scale));
      const height = Math.max(1, Math.round(h * scale));
      context.imageSmoothingQuality = 'high';
      context.drawImage(
        image,
        Math.floor((side - width) / 2),
        Math.floor((side - height) / 2),
        width,
        height,
      );
      for (const quality of [0.9, 0.72]) {
        signal.throwIfAborted();
        let blob = native
          ? await new Promise<Blob | null>((resolve) =>
              canvas.toBlob(resolve, 'image/webp', quality),
            )
          : null;
        if (blob?.type !== 'image/webp') {
          native = false;
          const encode = await fallbackEncoder();
          signal.throwIfAborted();
          const pixels = context.getImageData(0, 0, side, side);
          blob = new Blob([await encode(pixels, { quality: quality * 100 })], {
            type: 'image/webp',
          });
        }
        if (blob.size <= maxOutput) {
          const data = new Uint8Array(await blob.arrayBuffer());
          let binary = '';
          for (const byte of data) binary += String.fromCharCode(byte);
          return { base64: btoa(binary), side, bytes: data.length };
        }
      }
      if (side === 32) throw new Error('This image could not be compressed into a project logo.');
      side = Math.max(32, Math.floor(side * 0.75));
    }
  } finally {
    if (cancelLoad) signal.removeEventListener('abort', cancelLoad);
    image.removeAttribute('src');
    URL.revokeObjectURL(url);
  }
}
