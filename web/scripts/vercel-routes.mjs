// Serve the public game from Vite's static output. Railway still verifies
// room membership, so all API requests must reach it with their session cookies.
import { mkdirSync, writeFileSync } from 'node:fs';

const raw = process.env.VITE_BACKEND_URL?.trim();
const backend = URL.parse(raw ?? '');
if (!backend || backend.protocol !== 'https:' || backend.href !== backend.origin + '/') {
  throw new Error('Set VITE_BACKEND_URL to the public Railway HTTPS origin without a path.');
}

// Vercel imports the project before running its build. Resolve the external destination here.
const routes = [
  { src: '^/api/(.*)$', dest: backend.origin + '/api/$1' },
  // Keep invite URLs out of cross-site referrers and search results.
  {
    src: '^/.*$',
    headers: {
      'Referrer-Policy': 'same-origin',
      'X-Robots-Tag': 'noindex, nofollow',
      'X-Content-Type-Options': 'nosniff',
    },
    continue: true,
  },
  { src: '^/(play|rooms|melee)/?$', dest: '/$1/index.html' },
  { src: '^/$', dest: '/index.html' },
  { handle: 'filesystem' },
];
mkdirSync('.vercel/output', { recursive: true });
writeFileSync('.vercel/output/config.json', JSON.stringify({ version: 3, routes }, null, 2) + '\n');
