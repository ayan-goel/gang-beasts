import {expect, test} from '@playwright/test';
import {generateKeyPairSync,scryptSync} from 'node:crypto';
import {createRequire} from 'node:module';
import {createServer} from 'node:http';
import {once} from 'node:events';

test('a native passcode form preserves its Origin and redirects back to the room invitation',async({page})=>{
  const origin='https://gangbbeasts.vercel.app';
  const salt='12'.repeat(24);
  const {privateKey}=generateKeyPairSync('ed25519');
  const prior=process.env.JELLY_ACCESS;
  const handler=createRequire(import.meta.url)('../scripts/access.cjs');
  const local=createServer((req,res)=>{
    // Translate only a genuine same-origin POST from the local listener.
    // A null or absent Origin must reach the real guard unchanged.
    if(req.headers.origin==='http://'+req.headers.host) req.headers.origin=origin;
    if(req.method==='GET' && req.headers.cookie?.includes('__Host-jelly=')) {
      res.end('Private lobby');
      return;
    }
    return handler(req,res);
  });
  try {
    process.env.JELLY_ACCESS=JSON.stringify({
      salt,hash:scryptSync('fixture',salt,32,{N:32768,maxmem:67108864}).toString('hex'),
      key:privateKey.export({format:'der',type:'pkcs8'}).toString('base64'),
    });
    local.listen(0,'127.0.0.1');
    await once(local,'listening');
    const address=local.address();
    if (!address || typeof address==='string') throw Error('Missing test listener');
    const invite='http://127.0.0.1:'+address.port+'/rooms/?code=ABCDEF';
    const first=await page.goto(invite);
    expect(first?.status()).toBe(401);
    await page.getByLabel('Passcode').fill('fixture');
    const post=page.waitForResponse(r=>r.request().method()==='POST');
    await page.getByRole('button',{name:'Enter game'}).click();
    expect((await post).status()).toBe(303);
    await expect(page.getByText('Private lobby')).toBeVisible();
    expect(page.url()).toBe(invite);
  }finally{
    local.close();
    if(prior===undefined) delete process.env.JELLY_ACCESS;
    else process.env.JELLY_ACCESS=prior;
  }
});
