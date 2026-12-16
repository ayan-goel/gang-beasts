import {execFileSync} from 'node:child_process';
import {mkdirSync,writeFileSync} from 'node:fs';
import {resolve} from 'node:path';

const destination=resolve(process.argv[2]);
const origin='http://localhost:'+Number(process.env.PREVIEW_PORT??5325);
const session=(process.env.AGENT_BROWSER_SESSION??'jelly')+'-render';
const browser=(...args)=>execFileSync('agent-browser',['--session',session,'--pin-tab',...args],{encoding:'utf8',maxBuffer:8*1024*1024,timeout:90000});
const jobs=new Map([['fighter.png','icon()'],['jelly-melee.jpg','shareCover()']]);
for(const color of Array.from({length:8},(_,i)=>i)) jobs.set('outfits-'+color+'.webp','atlas('+color+')');
mkdirSync(destination,{recursive:true});
browser('tab','new',origin+'/');
browser('snapshot','-i');
try {
  const {relay,classic}=JSON.parse(browser('eval','import("/scripts/preview-studio.js").then(m=>m.catalog)'));
  for(const id of relay)jobs.set('card-'+id+'.webp','arena("'+id+'",true)');
  for(const id of classic)jobs.set(id+'.webp','arena("'+id+'",false)');
  for(const [file,call] of jobs) {
    if(process.argv.length>3&&!process.argv.slice(3).includes(file))continue;
    const encoded=JSON.parse(browser('eval','(async()=>{const studio=await import("/scripts/preview-studio.js");return studio.'+call+'})()'));
    const bytes=Buffer.from(encoded,'base64');
    if(bytes.length<1200)throw new Error('Incomplete render '+file);
    writeFileSync(resolve(destination,file),bytes);
    console.log(file,bytes.length);
  }
}finally{browser('tab','close');}
