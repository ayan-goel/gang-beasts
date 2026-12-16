const crypto = require('node:crypto');
const {promisify} = require('node:util');
const {readFile} = require('node:fs/promises');
const path = require('node:path');

const cookie = '__Host-jelly';
const ttl = 86400;
const scrypt = promisify(crypto.scrypt);
const media = {
  html:'text/html; charset=utf-8', css:'text/css', js:'text/javascript', png:'image/png',
  webp:'image/webp', wasm:'application/wasm', glb:'model/gltf-binary', ktx2:'image/ktx2',
  woff2:'font/woff2', mp3:'audio/mpeg', txt:'text/plain',
};

function credentials() {
  // Only the production function receives the verifier and signing key.
  // A preview or a misconfigured deployment must serve no game files.
  const {key,hash,salt} = JSON.parse(process.env.JELLY_ACCESS);
  if (!/^[0-9a-f]{64}$/.test(hash) || !/^[0-9a-f]{48}$/.test(salt)) throw Error('Invalid verifier');
  const signer = crypto.createPrivateKey({key:Buffer.from(key,'base64'), format:'der', type:'pkcs8'});
  return {signer, hash:Buffer.from(hash,'hex'), salt};
}

function valid(raw, signer, now) {
  const tokens = (raw ?? '').split(';').map(pair=>pair.trim()).filter(pair=>pair.startsWith(cookie+'='));
  if (tokens.length !== 1) return false;
  const match = /^(jelly-v1\.(\d{10})\.[a-f0-9]{32})\.([a-f0-9]{128})$/.exec(tokens[0].slice(cookie.length+1));
  return match && Number(match[2])>now && Number(match[2])<=now+ttl+60 &&
    crypto.verify(null,Buffer.from(match[1]),crypto.createPublicKey(signer),Buffer.from(match[3],'hex'));
}

function locked(res, message, status=401) {
  res.writeHead(status, {'Content-Type':media.html, 'Content-Security-Policy':
    "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'"});
  res.end(`<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Private game</title><style>
*{box-sizing:border-box}body{margin:0;min-height:100svh;display:grid;place-items:center;color:#fff6df;background:radial-gradient(ellipse at 25% 0%,#993856,transparent 67%),#201532;font:600 1rem system-ui}
form{width:min(90vw,23rem);padding:2rem;background:#271935;border:2px solid #f49276;border-radius:28px;box-shadow:0 12px #170e24}
h1{font:italic 1000 2.1rem system-ui;letter-spacing:-.06em;color:#ffda60;margin:0 0 1.5rem}
input,button{display:block;width:100%;font:inherit;border-radius:12px;padding:.9rem;border:0;margin:.5rem 0}
button{color:#291435;background:#ffd45c;cursor:pointer;box-shadow:0 4px #e58640;font-weight:900}
p{font-size:.9rem;color:#ffd8bd}</style>
<form method="post"><h1>PRIVATE GAME</h1><label>Passcode<input name="passcode" required type="password" autocomplete="current-password" autofocus></label>
<p role="status">${message}</p><button>Enter game</button></form></html>`);
}

// Limit expensive password checks per warm instance. The signing key stays
// independent of the passphrase so a cookie gives no offline password oracle.
let attempts = [];
async function login(req,res,auth,now) {
  if (req.headers.origin !== 'https://gangbbeasts.vercel.app' ||
      req.headers['content-type']?.split(';')[0] !== 'application/x-www-form-urlencoded') {
    return locked(res,'Use the private game link.',403);
  }
  attempts = attempts.filter(t=>t>now-60);
  if (attempts.length>=8) return locked(res,'Try again in a minute.',429);
  attempts.push(now);
  let body = '';
  for await (const chunk of req) {
    body+=chunk;
    if (body.length>4096) return locked(res,'Invalid request.',400);
  }
  const input = new URLSearchParams(body).get('passcode');
  const digest = input && await scrypt(input,auth.salt,32,{N:32768,maxmem:67108864});
  if (!digest || !crypto.timingSafeEqual(digest,auth.hash)) return locked(res,'Incorrect passcode.');
  const payload = 'jelly-v1.'+(now+ttl)+'.'+crypto.randomBytes(16).toString('hex');
  const signature = crypto.sign(null,Buffer.from(payload),auth.signer).toString('hex');
  res.setHeader('Set-Cookie',cookie+'='+payload+'.'+signature+'; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age='+ttl);
  // Keep invitation codes and stage selections without accepting redirect URLs.
  res.writeHead(303,{Location:''+returnPath(req)});
  res.end();
}

function returnPath(req) {
  const url = new URL(req.url,'https://gangbbeasts.vercel.app');
  const page = url.searchParams.get('gamepath') ?? url.pathname.slice(1);
  url.searchParams.delete('gamepath');
  return (/^(?:play|melee|rooms)\/?$/.test(page) ? '/'+page.replace(/\/$/,'')+'/' : '/')+url.search;
}

module.exports = async function access(req,res) {
  res.setHeader('Cache-Control','private, no-store');
  res.setHeader('Vercel-CDN-Cache-Control','no-store');
  res.setHeader('X-Content-Type-Options','nosniff');
  // A native POST needs the same-origin Origin header. Suppress referrers to other sites.
  res.setHeader('Referrer-Policy','same-origin');
  res.setHeader('X-Robots-Tag','noindex, nofollow');
  const now=Math.floor(Date.now()/1000);
  let auth;
  try { auth=credentials(); }
  catch { return locked(res,'Private game unavailable.',503); }
  if (req.method==='POST') return login(req,res,auth,now);
  if (!valid(req.headers.cookie,auth.signer,now)) return locked(res,'');
  if (!['GET','HEAD'].includes(req.method)) { res.writeHead(405); return res.end(); }

  const url=new URL(req.url,'https://gangbbeasts.vercel.app');
  let file=url.searchParams.get('gamepath') ?? url.pathname.slice(1);
  if (file==='' || file==='access') file='index.html';
  if (/^(?:melee|play|rooms)\/?$/.test(file)) file=file.replace(/\/$/,'')+'/index.html';
  // Only single-level build artifacts live below site/. Never expose the
  // function, its configuration, or arbitrary paths through a rewrite parameter.
  const mime=media[path.extname(file).slice(1)];
  if (!mime || !/^(?:(?:melee|play|rooms)\/index\.html|index\.html|bean\.png|BRICOLAGE-OFL\.txt|assets\/[a-zA-Z0-9_.-]+)$/.test(file)) {
    res.writeHead(404); return res.end();
  }
  let bytes;
  try { bytes=await readFile(path.join(__dirname,'site',file)); }
  catch { res.writeHead(404); return res.end(); }
  res.writeHead(200,{'Content-Type':mime,'Content-Length':bytes.length});
  res.end(req.method==='HEAD'?undefined:bytes);
};
