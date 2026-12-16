// Offline art pass. Only the exported WebPs go into the Vite application.
// Reuse the actual rig, wardrobe materials, camera poses and stage geometry
// so changes to a fighter cannot silently leave a second model in the gallery.
import * as T from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {MeshoptDecoder} from 'three/addons/libs/meshopt_decoder.module.js';
import init,{jelly_definition} from '../src/generated/wasm/brawler_wasm.js';
import modelURL from '../../assets/fighters/sprout.glb?url';
import rootMap from '../../assets/maps/skyline/map.json';
import classicMaps from '../../assets/maps/tour.json';
import {District} from '../src/rendering/relay/District';
import {TourStage,palette,venues} from '../src/rendering/relay/TourStage';
import {Wardrobe,costumes,looks} from '../src/rendering/relay/Wardrobe';
import {poseArm} from '../src/rendering/relay/portrait';
import {FighterSkin} from '../src/rendering/fighter/FighterSkin';
import {TourView} from '../src/rendering/tour/TourView';
import {SkylineView} from '../src/rendering/SkylineView';
import {stagePalette} from '../src/rendering/tour/palette';

const maps=[rootMap,...classicMaps];
export const catalog={relay:venues,classic:maps.map(m=>m.id)};
const renderer=new T.WebGLRenderer({alpha:true,antialias:true,preserveDrawingBuffer:true});
renderer.toneMapping=T.ACESFilmicToneMapping;
renderer.toneMappingExposure=1.04;
renderer.shadowMap.type=T.PCFSoftShadowMap;
const camera=new T.PerspectiveCamera(38,1,.05,180);
const world=new T.Scene();
const sun=new T.DirectionalLight(0xffd6a1,3.35);
sun.castShadow=true;
sun.shadow.mapSize.setScalar(1536);
Object.assign(sun.shadow.camera,{left:-10,right:10,top:10,bottom:-10,near:.2,far:50});
sun.shadow.normalBias=.012;
sun.shadow.bias=-.00022;
const bounce=new T.HemisphereLight(0xe7ebff,0xe6a0bd,1.6);
const fill=new T.DirectionalLight(0xc3d8ff,1.3);
fill.position.set(3,4,6);
world.add(sun,sun.target,bounce,fill);
const roof=new T.Scene();
const [{scene:model},closet,{district,normal}]=await Promise.all([
  new GLTFLoader().setMeshoptDecoder(MeshoptDecoder).loadAsync(modelURL),
  costumes(),District.load(renderer,roof,rootMap,true),init(),
]);
const rig=JSON.parse(jelly_definition());
const cast=[0,1].map(i=>{
  const fighter=new FighterSkin(model,rig,palette[i],i);
  world.add(fighter.root);
  return {fighter,wardrobe:new Wardrobe(fighter,closet,normal,i)};
});
const axis=new T.Vector3(0,1,0);
function pose(slot,look,tint,at,angle) {
  const {fighter,wardrobe}=cast[slot];
  fighter.root.visible=true;
  fighter.setKit(palette[tint],slot);
  wardrobe.select(look);
  const states=new Float32Array(15*14);
  const turn=new T.Quaternion().setFromAxisAngle(axis,angle);
  rig.bodies.forEach(({part,position},i)=>{
    const p=new T.Vector3(...position),q=turn.clone();
    if(part.endsWith('arm')||part.endsWith('hand'))poseArm(wardrobe.name,part,slot,p,q);
    p.applyQuaternion(turn).add(at).toArray(states,i*14);
    q.toArray(states,i*14+3);
  });
  wardrobe.pose(states,0);
  return states;
}

function reset(width,height) {
  renderer.setSize(width,height,false);
  renderer.setViewport(0,0,width,height);
  renderer.setClearColor(0,0);
  renderer.autoClear=true;
  renderer.shadowMap.enabled=false;
  world.fog=null;
  world.background=null;
  sun.position.set(-4,7,6);
  sun.color.set('#ffe6c4');
  bounce.color.set('#e7ebff');
  bounce.groundColor.set('#e6a0bd');
  camera.aspect=width/height;
  camera.updateProjectionMatrix();
  for(const {fighter} of cast)fighter.root.visible=false;
}
const save=(mime='image/webp')=>renderer.domElement.toDataURL(mime,.87).split(',')[1];

export function atlas(color) {
  const size=160;
  reset(6*size,5*size);
  camera.aspect=1;
  camera.updateProjectionMatrix();
  camera.position.set(0,1.09,3.10);
  camera.lookAt(0,.88,0);
  renderer.clear();
  renderer.autoClear=false;
  // One sheet per tint keeps a change of outfit instant without downloading
  // the other seven palettes or starting a WebGL context in the room form.
  for(let i=0;i<looks.length;i++) {
    renderer.setViewport((i%6)*size,(4-Math.floor(i/6))*size,size,size);
    pose(0,i,color,new T.Vector3(),Math.PI-.24);
    renderer.render(world,camera);
  }
  return save();
}

export function icon() {
  reset(256,256);
  pose(0,24,0,new T.Vector3(),Math.PI-.12);
  camera.position.set(0,1.31,1.02);
  camera.lookAt(0,1.27,0);
  renderer.render(world,camera);
  return save('image/png');
}

async function classic(map) {
  const sky=map.tour?'tour/art/'+map.id+'-sky.webp':'art/station-sky.webp';
  const print=map.tour?'tour/art/'+map.id+'-floor.webp':'art/studio-deck.webp';
  const [skyMap,floor]=await Promise.all([sky,print].map(file=>new T.TextureLoader().loadAsync('/src/rendering/'+file)));
  floor.colorSpace=skyMap.colorSpace=T.SRGBColorSpace;
  if(map.tour)floor.wrapS=floor.wrapT=T.RepeatWrapping;
  const view=map.tour?new TourView(map,floor):new SkylineView(map,floor);
  world.background=skyMap;
  world.fog=new T.FogExp2(map.tour?stagePalette(map.id).haze:'#ffc6a3',.019);
  return view;
}

// Frame across the two spawn points. The lower angle keeps faces clear
// in narrow lobby crops while the wider stage picker shows the scenery.
export async function arena(id,relay) {
  reset(1280,800);
  renderer.shadowMap.enabled=true;
  const map=maps.find(m=>m.id===id);
  const props=new Float32Array(map.objects.flatMap(o=>[...o.center,0,0,0,1,1]));
  const match={arenaTick:0,visible:[true,true],phase:'playing',hazard:'quiet'};
  const [a,b]=map.spawns.map(s=>new T.Vector3(...s.position));
  const centre=a.clone().lerp(b,.5);
  const yaw=Math.atan2(a.z-b.z,b.x-a.x)*.62;
  const dist=Math.max(9.55,a.distanceTo(b)*1.98);
  const pitch=.39;
  camera.position.set(Math.sin(yaw)*Math.cos(pitch),Math.sin(pitch),Math.cos(yaw)*Math.cos(pitch));
  camera.position.multiplyScalar(dist).add(centre);
  camera.position.y+=1.04;
  camera.lookAt(centre.x,1.04,centre.z);
  const poses=[pose(0,24,0,a,Math.PI+yaw+.43),pose(1,25,1,b,Math.PI+yaw-.44)];
  let view;
  if(relay) {
    if(!venues.includes(id))throw new Error('Missing stage '+id);
    if(id==='skyline'){
      view=district;
      world.background=roof.background;
      district.update(props,match,1,camera);
    } else {
      view=await TourStage.load(map);
      world.background=view.sky;
      view.update(props,match,1,poses);
    }
    sun.position.set(...(view.spec?.sunPosition??[-8,10,-6]));
    sun.color.set(view.spec?.sun??'#ffd6a1');
    bounce.color.set(view.spec?.fill??'#e7ebff');
    bounce.groundColor.set(view.spec?.floor??'#e6a0bd');
    world.fog=new T.Fog(view.spec?.haze??'#ffb59f',dist+1,dist+54);
  }else{
    view=await classic(map);
    view.update(props,'quiet',.1,poses,match);
  }
  const root=view===district?roof:view.root;
  world.add(root);
  renderer.render(world,camera);
  const pixels=save();
  root.removeFromParent();
  if(view!==district) {
    world.background.dispose();
    root.traverse(part=>{
      if(part.isMesh) {
        part.geometry.dispose();
        for(const material of [part.material].flat()){
          material.map?.dispose();
          material.dispose();
        }
      }
    });
  }
  return pixels;
}
export {shareCover} from './share-cover.js';
