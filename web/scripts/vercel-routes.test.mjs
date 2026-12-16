import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import {generateKeyPairSync,scryptSync,verify} from 'node:crypto';
import {mkdirSync,writeFileSync,readdirSync} from 'node:fs';
import {createServer} from 'node:http';
import {once} from 'node:events';
import {createRequire} from 'node:module';

test('the web project imports before a backend URL exists and builds a concrete API route', () => {
  const config = JSON.parse(readFileSync(new URL('../vercel.json', import.meta.url)));
  assert.equal(config.framework, 'vite');
  assert.equal(config.rewrites, undefined);
  const root = mkdtempSync(join(tmpdir(), 'skyline-vercel-'));
  try {
    const script = fileURLToPath(new URL('./vercel-routes.mjs', import.meta.url));
    const backend = 'https://test.up.railway.app';
    execFileSync(process.execPath, [script], { cwd: root, env: { VITE_BACKEND_URL: backend } });
    const output = JSON.parse(readFileSync(join(root, '.vercel/output/config.json')));
    assert.equal(output.version, 3);
    const resolve = path => {
      const route = output.routes.find(r => r.src && new RegExp(r.src).test(path));
      return route && path.replace(new RegExp(route.src), route.dest);
    };
    assert.equal(resolve('/api/rooms/ABCDEF/join'), backend + '/api/rooms/ABCDEF/join');
    for (const page of ['rooms', 'play', 'melee']) {
      assert.equal(resolve('/' + page + '/'), '/access?gamepath=' + page + '/');
      assert.equal(resolve('/' + page), '/access?gamepath=' + page);
    }
    assert.equal(resolve('/playground/'), '/access?gamepath=playground/');
    assert.equal(resolve('/'), '/access?gamepath=');
    assert.equal(resolve('/assets/game.wasm'), '/access?gamepath=assets/game.wasm');
    assert.deepEqual(readdirSync(join(root,'.vercel/output/static')), []);
    assert.throws(() => execFileSync(process.execPath, [script], {
      cwd: root, env: { VITE_BACKEND_URL: backend + '/api' }, stdio: 'pipe',
    }), /VITE_BACKEND_URL/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('private deployment serves pages and modules only after a same-origin sign-in', async () => {
  const root=mkdtempSync(join(tmpdir(),'jelly-private-'));
  const origin='https://gangbbeasts.vercel.app';
  const {privateKey,publicKey}=generateKeyPairSync('ed25519');
  const salt='ab'.repeat(24);
  const env=process.env.JELLY_ACCESS;
  const server=createServer();
  try {
    execFileSync(process.execPath,[fileURLToPath(new URL('./vercel-routes.mjs',import.meta.url))],
      {cwd:root,env:{VITE_BACKEND_URL:'https://example.org'}});
    const fn=join(root,'.vercel/output/functions/access.func');
    mkdirSync(join(fn,'site/assets'),{recursive:true});
    writeFileSync(join(fn,'site/index.html'),'private page');
    writeFileSync(join(fn,'site/assets/game.wasm'),'private module');
    server.on('request',createRequire(import.meta.url)(join(fn,'index.cjs')));
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    const base='http://127.0.0.1:'+server.address().port;
    delete process.env.JELLY_ACCESS;
    assert.equal((await fetch(base)).status,503);
    process.env.JELLY_ACCESS=JSON.stringify({
      key:privateKey.export({format:'der',type:'pkcs8'}).toString('base64'),salt,
      hash:scryptSync('fixture+only',salt,32,{N:32768,maxmem:67108864}).toString('hex'),
    });
    for(const path of ['/','/melee/','/rooms/','/assets/game.wasm','/access?gamepath=assets/game.wasm']) {
      const denied=await fetch(base+path);
      assert.equal(denied.status,401);
      assert.match(denied.headers.get('cache-control'),/no-store/);
      assert.match(await denied.text(),/Passcode/);
    }
    const submit=(passcode,source=origin)=>fetch(base+'/access?gamepath=rooms/&code=ABCDEF',
      {method:'POST',redirect:'manual',headers:{Origin:source},body:new URLSearchParams({passcode})});
    assert.equal((await submit('fixture+only','https://example.org')).status,403);
    assert.equal((await submit('wrong')).status,401);
    const login=await submit('fixture+only');
    assert.equal(login.status,303);
    assert.equal(login.headers.get('location'),'/rooms/?code=ABCDEF');
    const grant=login.headers.get('set-cookie');
    assert.match(grant,/HttpOnly; Secure; SameSite=Lax; Path=\//);
    const cookie=grant.split(';')[0];
    const body=cookie.split('=')[1];
    const dot=body.lastIndexOf('.');
    assert.ok(verify(null,Buffer.from(body.slice(0,dot)),publicKey,Buffer.from(body.slice(dot+1),'hex')));
    const read=(url,token=cookie)=>fetch(base+url,{headers:{Cookie:token}});
    assert.equal(await (await read('/')).text(),'private page');
    assert.equal(await (await read('/access?gamepath=assets/game.wasm')).text(),'private module');
    assert.equal((await read('/access?gamepath=../index.cjs')).status,404);
    assert.equal((await read('/',cookie+'0')).status,401);
    assert.equal((await read('/',cookie+'; '+cookie)).status,401);
    for(let i=0;i<6;i++)assert.equal((await submit('bad')).status,401);
    assert.equal((await submit('bad')).status,429);
  } finally {
    if(env===undefined) delete process.env.JELLY_ACCESS;
    else process.env.JELLY_ACCESS=env;
    server.close();
    rmSync(root,{recursive:true,force:true});
  }
});
