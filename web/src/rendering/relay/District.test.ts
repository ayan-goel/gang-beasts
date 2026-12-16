import {readFileSync} from 'node:fs';
import {expect,it} from 'vitest';
import {Box3,Vector3} from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {MeshoptDecoder} from 'three/addons/libs/meshopt_decoder.module.js';

it('keeps Blender props aligned to their live collision extents after meshopt decoding', async()=>{
  const bytes = new Uint8Array(readFileSync(new URL('../../../../assets/maps/relay/district.glb',import.meta.url)));
  const {scene}=await new GLTFLoader().setMeshoptDecoder(MeshoptDecoder).parseAsync(bytes.buffer,'');
  for (const [name,size] of Object.entries({Cooler:[2.5,1.1,1.4],Case:[1,1.1,1],Bridge:[2,.44,8]})) {
    const box = new Box3().setFromObject(scene.getObjectByName(name)!);
    const extent=box.getSize(new Vector3());
    // Decorative lips and latches can protrude a little. Larger differences
    // let a palm visibly miss its target or leave a foot hanging in space.
    expect(box.getCenter(new Vector3()).length()).toBeLessThan(.12);
    expect(extent.distanceTo(new Vector3(...size))).toBeLessThan(.25);
  }
  for (const name of ['Gull','Jib','Train','Traffic','Mast','Lights','Deck','Paint']) {
    expect(scene.getObjectByName(name)).toBeDefined();
  }
});

it('loads both halves of every outfit on the correct rig centres',async()=>{
  const bytes=new Uint8Array(readFileSync(new URL('../../../../assets/fighters/wardrobe.glb',import.meta.url)));
  const {scene}=await new GLTFLoader().setMeshoptDecoder(MeshoptDecoder).parseAsync(bytes.buffer,'');
  for (const name of ['Chef','DJ','Pond','Shark','Courier','Pilot']) {
    for (const region of ['Head','Chest']) {
      const bounds=new Box3().setFromObject(scene.getObjectByName(name+region)!);
      expect(bounds.getCenter(new Vector3()).length()).toBeLessThan(.48);
      expect(bounds.getSize(new Vector3()).length()).toBeLessThan(1.35);
    }
  }
});
