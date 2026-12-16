import {readFileSync} from 'node:fs';
import {beforeAll, expect, it} from 'vitest';
import {Box3, Group, Mesh, MeshStandardMaterial, Quaternion, Texture, Vector3} from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {MeshoptDecoder} from 'three/addons/libs/meshopt_decoder.module.js';
import {FighterSkin} from '../fighter/FighterSkin';
import type {RigDefinition} from '../../game/rigDefinition';
import {looks, Wardrobe} from './Wardrobe';

let closet: Group, body: Group;
const rig: RigDefinition = JSON.parse(readFileSync(new URL('../../../../config/character.json',import.meta.url),'utf8'));

beforeAll(async()=>{
  const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);
  const read = async(name:string) => {
    const bytes = new Uint8Array(readFileSync(new URL('../../../../assets/fighters/'+name+'.glb',import.meta.url)));
    return (await loader.parseAsync(bytes.buffer,'')).scene;
  };
  [closet,body] = await Promise.all([read('wardrobe'),read('sprout-light')]);
});

it('keeps the seven original slots stable and exports one mesh per outfit anchor',()=>{
  expect(looks).toHaveLength(29);
  expect(looks.slice(0,7).map(([id])=>id)).toEqual(['Pilot','Bare','Pond','Chef','DJ','Courier','Shark']);
  expect(new Set(looks.map(([,label])=>label)).size).toBe(looks.length);
  expect(closet.children).toHaveLength((looks.length-1)*2);
  for (const [id,,color] of looks) {
    expect(color).toMatch(/^#[0-9a-f]{6}$/);
    if (id==='Bare') continue;
    for (const suffix of ['Head','Chest']) {
      const item=closet.getObjectByName(id+suffix) as Mesh;
      expect(item, id+suffix).toBeInstanceOf(Mesh);
      expect(item.geometry.getAttribute('color')).toBeDefined();
      // Batched accessories need bone-local coordinates. A world-space export
      // puts the hat a full body length above its wearer after the first step.
      const bounds=new Box3().setFromObject(item);
      expect(bounds.getCenter(new Vector3()).length(),item.name).toBeLessThan(.48);
      expect(bounds.getSize(new Vector3()).length(),item.name).toBeLessThan(id==='Cherub' ? 1.55 : 1.35);
      expect(bounds.min.y,item.name).toBeGreaterThan(suffix==='Chest'?-.28:id==='Violet'?-.43:-.23);
      expect(bounds.max.y,item.name).toBeLessThan(suffix==='Chest'?.27:.64);
    }
  }
});

it('follows independent head and chest poses without replacing the body or the other player’s outfit',()=>{
  const skins=['#ff4938','#1591ff'].map((color,i)=>new FighterSkin(body,rig,color,i));
  const wardrobes=skins.map((skin,i)=>new Wardrobe(skin,closet,new Texture(),i));
  const first=skins[0]!, second=skins[1]!;
  const states=new Float32Array(rig.bodies.length*14);
  const turns=[new Quaternion().setFromAxisAngle(new Vector3(0,1,0),1.4),
    new Quaternion().setFromAxisAngle(new Vector3(1,0,0),-.8)];
  rig.bodies.forEach((_,i)=>{
    states.set([3,1.2-i*.1,-2],14*i);
    (turns[i]??new Quaternion()).toArray(states,14*i+3);
  });
  const geometry=first.mesh.geometry;
  wardrobes[1]!.select(2);
  const otherHat=second.root.getObjectByName('PondHead')!;
  expect(otherHat).toBeDefined();
  for(const [index,[stem]] of looks.entries()) {
    wardrobes[0]!.select(index);
    wardrobes[0]!.pose(states,0);
    first.root.updateMatrixWorld(true);
    expect(first.mesh.geometry).toBe(geometry);
    expect(second.root.getObjectByName('PondHead')).toBe(otherHat);
    const visible: string[]=[];
    first.root.traverseVisible(item=>{if(item instanceof Mesh && /Head$|Chest$/.test(item.name)) visible.push(item.name);});
    expect(visible).toEqual(stem==='Bare'?[]:[stem+'Head',stem+'Chest']);
    if(stem==='Bare') continue;
    ['Head','Chest'].forEach((suffix,i)=>{
      const item = first.root.getObjectByName(stem+suffix)!;
      const anchor = item.parent!;
      expect(anchor.getWorldPosition(new Vector3()).distanceTo(new Vector3().fromArray(states,14*i))).toBeLessThan(1e-6);
      expect(anchor.getWorldQuaternion(new Quaternion()).angleTo(turns[i]!)).toBeLessThan(1e-5);
    });
  }
  expect((first.mesh.material as MeshStandardMaterial).normalMap?.channel).toBe(1);
  skins.forEach(skin=>skin.dispose());
});
