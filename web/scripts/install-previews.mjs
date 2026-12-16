import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync,copyFileSync,mkdirSync,readdirSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';

const root=fileURLToPath(new URL('../../',import.meta.url));
const input=resolve(process.argv[2]);
const sources=[
  'assets/fighters/sprout.glb','assets/fighters/sprout.ktx2','assets/fighters/wardrobe.glb',
  'crates/engine/src/beast/rig.rs','web/src/rendering/relay/knit.ts',
  'web/src/rendering/relay/portrait.ts','web/src/rendering/relay/Wardrobe.ts',
  'web/src/rendering/fighter/palette.ts','web/src/menu/sunset-relay.webp',
  'web/scripts/preview-studio.js','web/scripts/share-cover.js',
];
const digest=file=>createHash('sha256').update(readFileSync(resolve(root,file))).digest('hex');
const cards=readdirSync(resolve(root,'assets/maps/relay-tour')).filter(name=>name.endsWith('.glb'))
  .map(name=>'card-'+name.replace('.glb','.webp'));
const classic=JSON.parse(readFileSync(resolve(root,'assets/maps/tour.json'))).map(m=>m.id+'.webp');
const outputs=[
  ...[...cards,'card-skyline.webp'].map(file=>'assets/maps/relay-tour/'+file),
  ...[...classic,'skyline.webp'].map(file=>'web/src/lobby/previews/'+file),
  ...Array.from({length:8},(_,i)=>'web/src/lobby/outfits/outfits-'+i+'.webp'),
  'web/public/fighter.png','web/public/jelly-melee.jpg',
];
// Validate the entire batch before replacing anything. A missing WebGL
// frame must never silently leave a single card from the previous fighter.
const batch=outputs.map(to=>{
  const from=resolve(input,to.split('/').at(-1));
  const data=readFileSync(from);
  if(data.length<1200 || (to.endsWith('.webp') && data.toString('ascii',8,12)!=='WEBP')) {
    throw Error('Missing or incomplete render for '+to);
  }
  return {from,to};
});
for(const {from,to} of batch){
  mkdirSync(dirname(resolve(root,to)),{recursive:true});
  copyFileSync(from,resolve(root,to));
}
const fingerprint=files=>Object.fromEntries(files.map(file=>[file,digest(file)]));
writeFileSync(resolve(root,'web/scripts/preview-assets.json'),
  JSON.stringify({sources:fingerprint(sources),outputs:fingerprint(outputs)},null,2)+'\n');
