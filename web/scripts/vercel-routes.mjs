import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';

const raw = process.env.VITE_BACKEND_URL?.trim();
const backend = URL.parse(raw ?? '');
if (!backend || backend.protocol !== 'https:' || backend.href !== backend.origin + '/') {
  throw new Error('Set VITE_BACKEND_URL to the public Railway HTTPS origin without a path.');
}

// Vercel imports the project before running its build. Resolve the external destination here.
const routes = [
  { src: '^/api/(.*)$', dest: backend.origin + '/api/$1' },
  { src: '^/(.*)$', dest: '/access?gamepath=$1' },
];
// The static directory is deliberately empty. A missing route must never
// make an authenticated HTML page or its WASM modules public via the CDN.
const fn = '.vercel/output/functions/access.func';
mkdirSync(fn, { recursive: true });
mkdirSync('.vercel/output/static', { recursive: true });
copyFileSync(new URL('./access.cjs',import.meta.url),fn+'/index.cjs');
writeFileSync(fn+'/.vc-config.json',JSON.stringify({
  runtime:'nodejs24.x', handler:'index.cjs', launcherType:'Nodejs', shouldAddHelpers:false,
}));
writeFileSync('.vercel/output/config.json', JSON.stringify({ version: 3, routes }, null, 2) + '\n');
