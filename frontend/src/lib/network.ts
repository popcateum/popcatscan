import { page } from '$app/state';
import { PUBLIC_CURRENCY_SYMBOL } from '$app/env/public';
export const DEFAULT_HEADER_TITLE = 'PopcatScan';
export type Branding = {
  revision: number;
  headerTitle: string;
  displayName: string | null;
  currencySymbol: string | null;
  siteLogo: string | null;
  chainLogo: string | null;
  favicon: string | null;
};
export function currencySymbol() {
  return (page.data.branding as Branding | null)?.currencySymbol || PUBLIC_CURRENCY_SYMBOL;
}
