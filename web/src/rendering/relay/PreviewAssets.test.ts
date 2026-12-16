import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {expect,it} from 'vitest';
import batch from '../../../scripts/preview-assets.json';
import {venues,palette} from './TourStage';

it('ships one complete set of previews from the current fighter and wardrobe',()=>{
  const root=new URL('../../../../',import.meta.url);
  const classic=JSON.parse(readFileSync(new URL('assets/maps/tour.json',root),'utf8')) as {id:string}[];
  const expected=[
    ...venues.map(id=>'assets/maps/relay-tour/card-'+id+'.webp'),
    ...[...classic,{id:'skyline'}].map(({id})=>'web/src/lobby/previews/'+id+'.webp'),
    ...palette.map((_,i)=>'web/src/lobby/outfits/outfits-'+i+'.webp'),
    'web/public/fighter.png','web/public/jelly-melee.jpg',
  ];
  expect(Object.keys(batch.outputs).sort()).toEqual(expected.sort());
  // Different GPUs produce small pixel differences. Check the approved
  // batch and its inputs instead of comparing a second GPU's rasterization.
  for(const [file,hash] of Object.entries({...batch.sources,...batch.outputs})){
    const data=readFileSync(new URL(file,root));
    expect(createHash('sha256').update(data).digest('hex'),'Re-render previews after changing '+file).toBe(hash);
  }
});
