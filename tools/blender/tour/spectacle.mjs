// Run after spectacle.py with the same intermediate directory and stage IDs.
import { NodeIO } from '@gltf-transform/core';
import { ALL_EXTENSIONS } from '@gltf-transform/extensions';
import { meshopt, weld } from '@gltf-transform/functions';
import { MeshoptEncoder } from 'meshoptimizer';
import { fileURLToPath } from 'node:url';
import { readFile, writeFile, mkdir, stat } from 'node:fs/promises';
import { resolve } from 'node:path';

const root = fileURLToPath(new URL('../../../', import.meta.url));
const maps = JSON.parse(await readFile(resolve(root, 'assets/maps/tour.json'), 'utf8'));
const output = resolve(root, 'assets/maps/relay-tour');
const keys = ['cloud-courier', 'ice-radio', 'carnival-wheel', 'orbital-dock', 'drum-machine'];
const [cache,...args] = process.argv.slice(2);
if (!cache) throw new Error('Supply the Blender output directory');
const selection = args.length ? args : keys;
await mkdir(output, {recursive:true});
await MeshoptEncoder.ready;
const io = new NodeIO().registerExtensions(ALL_EXTENSIONS)
  .registerDependencies({'meshopt.encoder':MeshoptEncoder});

for (const key of selection) {
  if (!keys.includes(key)) throw new Error('Unrecognized art set ' + key);
  const spec = maps.find(m=>m.id===key);
  const doc = await io.read(resolve(cache, key+'.glb'));
  // Preserve the thin offset of the painted markings from the landing plane.
  await doc.transform(weld(), meshopt({encoder:MeshoptEncoder,level:'medium',quantizePosition:16}));
  const info = JSON.parse(await readFile(resolve(cache, key+'.json'), 'utf8'));
  const expected = new Set(['Set','Lights', ...info.actors.map(a=>a.mesh)]);
  for (const obj of spec.objects) expected.add('Body'+obj.id);
  for (const mesh of doc.getRoot().listMeshes()) {
    const name=mesh.getName();
    if (!expected.delete(name) && !/^(?:Rig|Glow)[1-9]\d*$/.test(name))
      throw new Error(key+' unexpected mesh '+name);
    if (!mesh.listPrimitives()[0].getAttribute('COLOR_0')) throw new Error(name+' lacks vertex paint');
  }
  if (expected.size) throw new Error(key+' missing '+[...expected].join(', '));
  const file=resolve(output,key+'.glb');
  await io.write(file,doc);
  await writeFile(resolve(output,key+'.json'),JSON.stringify(info,null,2)+'\n');
  console.log(key, (await stat(file)).size, 'bytes');
}
