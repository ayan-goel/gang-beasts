# Private deployment

Production serves the game through the Vercel function in `web/scripts/access.cjs`. The build puts the Vite bundle under that function and leaves the public static directory empty. Only the production project has the sensitive `JELLY_ACCESS` environment variable. A missing value locks the site. Never prefix it with `VITE_`.

The server-side configuration holds a random 24-byte salt as hex text, a 32-byte scrypt verifier as hex (N 32768, r 8, p 1, salt supplied as the hex string), and a base64 PKCS#8 Ed25519 signing key. The property names are `salt`, `hash` and `key`. Set them as a single JSON object through the deployment provider's private environment settings. Keep the passphrase and private configuration out of the checkout and build output.

A successful login sets a host-only, Secure, HttpOnly cookie valid for 24 hours. Both the function and Railway verify its signature and expiry. Railway accepts direct WebSockets through single-use room tickets minted behind the gate. Only health and readiness probes remain open. Loopback development listeners can run without the gate. Set `JELLY_PRIVATE=1` to exercise denial locally.

Rotate the signing key together with the passphrase to invalidate existing grants. Update the public key in `crates/server/src/access.rs` and deploy both services together. Recheck logged-out asset, page, session and room requests as well as a signed-in match. A domain change also requires updating the allowed login origin and the backend's `BRAWLER_ORIGIN`.
