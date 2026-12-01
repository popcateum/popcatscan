export const reasons = [
  ['phishing', 'Phishing link'],
  ['impersonation', 'Impersonation'],
  ['misleading', 'Misleading project information'],
  ['abuse', 'Inappropriate content'],
  ['copyright', 'Unauthorized use of artwork'],
  ['privacy', 'Personal information'],
  ['suspicious_activity', 'Suspicious contract activity'],
  ['other', 'Other'],
] as const;
export async function evidenceImage(file: File): Promise<string> {
  if (!['image/jpeg', 'image/webp', 'image/png'].includes(file.type) || file.size > 8 * 1024 * 1024)
    throw Error('Choose a PNG, JPEG or WebP file up to 8 MiB.');
  const bitmap = await createImageBitmap(file);
  try {
    const factor = Math.min(1, 1280 / Math.max(bitmap.width, bitmap.height));
    const canvas = document.createElement('canvas');
    canvas.width = Math.max(1, Math.round(bitmap.width * factor));
    canvas.height = Math.max(1, Math.round(bitmap.height * factor));
    const ctx = canvas.getContext('2d');
    if (!ctx) throw Error('Image conversion is unavailable.');
    ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    for (const q of [0.82, 0.64, 0.42]) {
      const uri = canvas.toDataURL('image/webp', q);
      if (uri.startsWith('data:image/webp;base64,') && uri.length <= 540_000)
        return uri.split(',')[1];
    }
    throw Error('Crop the screenshot to a smaller area and retry.');
  } finally {
    bitmap.close();
  }
}
export type ReportSummary = {
  id: string;
  kind: string;
  address: string;
  tokenId: string;
  category: string;
  status: string;
  result: string | null;
  action: string | null;
  updatedAt: string;
};
export type Wallet = {
  request: (args: { method: string; params?: unknown[] }) => Promise<unknown>;
  on?: (event: string, cb: () => void) => void;
  removeListener?: (event: string, cb: () => void) => void;
};
