import { DESIGN_MODE } from '$app/env/public';

export const popcateum = DESIGN_MODE === 'popcateum';
export const defaultSiteLogo = popcateum ? '/images/Popcat.png' : '/brand.svg';
export const defaultFavicon = popcateum ? '/favicon-32x32.png' : '/brand.svg';
