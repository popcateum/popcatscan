import { createRemoteJWKSet, jwtVerify } from 'jose';

// Construct once per web process so key rotation and refresh throttling are shared.
export function adminAccess(teamDomain: string | undefined, audience: string | undefined) {
  if (!teamDomain || !/^[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\.cloudflareaccess\.com$/.test(teamDomain) || !audience?.trim()) {
    throw new Error('Set the Cloudflare Access team domain and application audience.');
  }
  const issuer = 'https://' + teamDomain;
  const keys = createRemoteJWKSet(new URL('/cdn-cgi/access/certs', issuer), { timeoutDuration: 5000 });
  return async (assertion: string | null) => {
    if (!assertion) return false;
    try {
      await jwtVerify(assertion, keys, {
        algorithms: ['RS256'], issuer, audience, requiredClaims: ['exp', 'sub']
      });
      return true;
    } catch {
      return false;
    }
  };
}
