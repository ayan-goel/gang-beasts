// Inspect the same decoded local frames and vertex colours as the browser.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {Box3,Mesh,Vector3} from '../../../web/node_modules/three/build/three.module.js';
import {GLTFLoader} from '../../../web/node_modules/three/examples/jsm/loaders/GLTFLoader.js';
import {MeshoptDecoder} from '../../../web/node_modules/three/examples/jsm/libs/meshopt_decoder.module.js';
const folder = new URL('../../../assets/maps/relay-tour/',import.meta.url);
const stages = JSON.parse(await readFile(new URL('../tour.json',folder)));
const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);
for (const name of ['cloud-courier','ice-radio','orbital-dock','carnival-wheel','drum-machine']) {
  const info=JSON.parse(await readFile(new URL(name+'.json',folder)));
  const asset=await readFile(new URL(name+'.glb',folder));
  const {scene}=await loader.parseAsync(Uint8Array.from(asset).buffer,'');
  const map=stages.find(m=>m.id===name);
  for(const field of ['sky','sun','floor','haze','fill']) assert.match(info[field],/^#[\da-f]{6}$/i);
  assert.equal(info.name,map.tour.name);
  assert.ok(info.actors.length);
  let triangles=0;
  const names=new Set(['Set','Lights']);
  for (const a of info.actors) {
    names.add(a.mesh);
    assert.ok(scene.getObjectByName(a.mesh));
    for(const v of [a.at,a.drift,a.spin].filter(Boolean)) assert.ok(v.length===3 && v.every(Number.isFinite));
    if(a.drift) assert.ok(a.period>0);
  }
  for(const obj of map.objects) {
    for(const prefix of ['Body','Glow','Rig']) names.add(prefix+obj.id);
    const mesh=scene.getObjectByName('Body'+obj.id);
    assert.ok(mesh, name+' body '+obj.id);
    const extents=new Box3().setFromObject(mesh);
    // Bevels and proper surface markings may be millimetres outside the
    // collider. Check both sides so an export offset cannot hide in the size.
    const half=new Vector3(...obj.half);
    for(const side of [extents.min.clone().negate(),extents.max]) {
      const diff=side.sub(half);
      assert.ok(Math.max(...diff.toArray().map(Math.abs)) <= .05, name+' '+obj.id+' '+diff.toArray());
    }
  }
  for(const piece of scene.children) {
    assert.ok(names.has(piece.name),piece.name);
    assert.ok(piece instanceof Mesh);
    const attrs=piece.geometry.attributes;
    for (const key of ['position','color','normal']) {
      assert.ok(attrs[key] && attrs[key].count===attrs.position.count);
      assert.ok(attrs[key].array.every(Number.isFinite));
    }
    triangles+=piece.geometry.index.count/3;
  }
  assert.ok(asset.length<2000000);
  console.log(name,asset.length,'bytes,',triangles,'base triangles,',map.objects.length,'bodies,',info.actors.length,'actors');
}
