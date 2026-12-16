// Usage: node industrial.mjs scratch-directory [stage ...]
import {NodeIO} from '@gltf-transform/core';
import {ALL_EXTENSIONS} from '@gltf-transform/extensions';
import {meshopt,weld} from '@gltf-transform/functions';
import {MeshoptEncoder} from 'meshoptimizer';
import {copyFile,readFile,stat,mkdir} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {resolve} from 'node:path';
import assert from 'node:assert/strict';
import {GLTFLoader} from '../../../web/node_modules/three/examples/jsm/loaders/GLTFLoader.js';
import {MeshoptDecoder} from '../../../web/node_modules/three/examples/jsm/libs/meshopt_decoder.module.js';
import {Box3} from '../../../web/node_modules/three/build/three.module.js';

const [dir,...names]=process.argv.slice(2);
const target=fileURLToPath(new URL('../../../assets/maps/relay-tour/',import.meta.url));
const maps=JSON.parse(await readFile(new URL('../../../assets/maps/tour.json',import.meta.url),'utf8'));
await mkdir(target,{recursive:true});
await MeshoptEncoder.ready;
const io=new NodeIO().registerExtensions(ALL_EXTENSIONS).registerDependencies({'meshopt.encoder': MeshoptEncoder});
const loader=new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);
const allowed=['metro-splice','kiln-line','crane-yard','rolling-stock'];
for (const name of names.length?names:allowed) {
  assert(allowed.includes(name));
  const source=resolve(dir,name);
  const meta=JSON.parse(await readFile(source+'.json','utf8'));
  const solids=maps.find(m=>m.id===name).objects;
  const doc=await io.read(source+'.glb');
  // Sixteen-bit positions leave room for fine painted lines on large backdrops.
  await doc.transform(weld(),meshopt({encoder:MeshoptEncoder,level:'medium',quantizePosition:16}));
  const output=resolve(target,name);
  await io.write(output+'.glb',doc);
  const size=(await stat(output+'.glb')).size;
  const {scene}=await loader.parseAsync(new Uint8Array(await readFile(output+'.glb')).buffer,'');
  scene.updateMatrixWorld();
  const nodes=new Set(['Set','Lights',...meta.actors.map(a=>a.mesh)]);
  let triangles=0;
  for (const {id,half} of solids) {
    const key='Body'+id;
    const body=scene.getObjectByName(key);
    assert(body?.isMesh,key);
    const bounds=new Box3().setFromObject(body);
    // Round-off and raised paint may move a visual edge by millimetres. The
    // physical top and the extreme sides must still match in either direction.
    for (const axis of ['x','y','z']) {
      const expected=half['xyz'.indexOf(axis)];
      assert(Math.abs(bounds.max[axis]-expected)<.05,key+' '+axis+' upper '+bounds.max[axis]);
      assert(Math.abs(bounds.min[axis]+expected)<.05,key+' '+axis+' lower '+bounds.min[axis]);
    }
    nodes.add(key);
    for (const extra of ['Glow','Rig']) if (scene.getObjectByName(extra+id)) nodes.add(extra+id);
  }
  for (const node of scene.children) {
    assert(nodes.delete(node.name),node.name);
    assert(node.geometry.attributes.color?.count>0,'Missing vertex colours on '+node.name);
    triangles+=node.geometry.index.count/3;
  }
  assert(!nodes.size,'Absent actor: '+[...nodes].join(', '));
  assert(size<2_000_000,'Stage exceeds 2 MB');
  await copyFile(source+'.json',output+'.json');
  console.log(name, size,'bytes',triangles,'triangles',solids.length,'solids',meta.actors.length,'actors');
}
