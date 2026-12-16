import * as T from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {MeshoptDecoder} from 'three/addons/libs/meshopt_decoder.module.js';
import {CameraObstacles} from '../CameraObstacles';
import type {SkylineMap,MatchView,ArenaPoint} from '../SkylineView';
import {ArenaWater} from '../tour/Water';

export const venues = ['skyline','cloud-courier','ice-radio','metro-splice','kiln-line',
  'orbital-dock','crane-yard','carnival-wheel','rolling-stock','drum-machine'] as const;
export const palette = ['#ff4938','#1591ff','#ffbd24','#27d599','#ad73ff','#ff76af','#a7de49','#657486'];

type Actor = {mesh:string;at:ArenaPoint;spin?:ArenaPoint;drift?:ArenaPoint;period?:number;loop?:boolean;glow?:boolean};
type Direction = {name:string;hint:string;sky:string;haze:string;sun:string;fill:string;floor:string;sunPosition:ArenaPoint;actors:Actor[]};
const art=import.meta.glob<Direction>('../../../../assets/maps/relay-tour/*.json',{eager:true,import:'default'});
const assets=import.meta.glob<string>('../../../../assets/maps/relay-tour/*.{webp,glb,mp3}',{eager:true,query:'?url',import:'default'});
const base='../../../../assets/maps/relay-tour/';

export function stageInfo(id:string) {
  return art[base+id+'.json'] ?? {name:'Sunset Relay',hint:'The roof edges break away. Stay clear when the wind picks up.'};
}
export const track = (id:string) => assets[base+id+'.mp3'];
export const thumbnail = (id:string) => assets[base+'card-'+id+'.webp'] ?? assets[base+'sky-'+id+'.webp'];

export function warning(map:SkylineMap,tick:number) {
  const next=map.tour?.motions.filter(m=>m.start>tick && m.start-tick<=180)
    .sort((a,b)=>a.start-b.start)[0];
  if(!next) return '';
  const part=map.objects[next.object-1]?.art?.replaceAll('-',' ') ?? 'platform';
  return part.toUpperCase()+'  /  '+Math.ceil((next.start-tick)/60);
}

export class TourStage {
  readonly root=new T.Group();
  readonly obstacles=new CameraObstacles();
  private readonly bodies:T.Group[]=[];
  private readonly lamps:{material:T.MeshStandardMaterial;starts:number[]}[]=[];
  private readonly actors:{group:T.Group;spec:Actor}[]=[];
  private readonly water?:ArenaWater;

  static async load(map:SkylineMap) {
    const id=map.id!, spec=art[base+id+'.json'];
    const mesh=assets[base+id+'.glb'];
    const sky=assets[base+'sky-'+id+'.webp'];
    if(!spec || !mesh) throw new Error('Missing venue '+id);
    const loader=new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);
    const [file,back]=await Promise.all([loader.loadAsync(mesh),sky?new T.TextureLoader().loadAsync(sky):undefined]);
    return new TourStage(map,spec,file.scene,back);
  }

  private constructor(map:SkylineMap,readonly spec:Direction,model:T.Group,readonly sky?:T.Texture) {
    if(sky) {sky.colorSpace=T.SRGBColorSpace;sky.repeat.set(1,.83);sky.offset.y=.03;}
    const lit = new T.MeshStandardMaterial({vertexColors:true,roughness:.58,metalness:.12});
    const glow = new T.MeshBasicMaterial({vertexColors:true,color:new T.Color().setScalar(2.1)});
    const mount=(name:string,parent:T.Group,emits=false,mat=lit)=>{
      const part=model.getObjectByName(name);
      if (!part) return;
      const instance=part.clone();
      instance.traverse(obj=>{
        if (obj instanceof T.Mesh) {
          obj.material=emits?glow:mat;
          obj.castShadow=!emits && parent!==this.root;
          obj.receiveShadow=!emits;
        }
      });
      parent.add(instance);
    };
    mount('Set',this.root);
    mount('Lights',this.root,true);
    for(const obj of map.objects){
      const node=new T.Group();
      node.position.set(...obj.center);
      const material=lit.clone();
      const starts=map.tour!.motions.filter(m=>m.object===obj.id).map(m=>m.start);
      if(starts.length) this.lamps.push({material,starts});
      // Keep local meshopt transforms on the children. The parent alone
      // follows the physics position and rotation, including moving anchors.
      mount('Body'+obj.id,node,false,material);
      if(!node.children.length) throw new Error('Missing body '+obj.id+' in '+map.id);
      mount('Glow'+obj.id,node,true);
      mount('Rig'+obj.id,node);
      this.bodies.push(node);
      this.obstacles.add(obj.half,node);
      this.root.add(node);
    }
    for(const actor of spec.actors) {
      const group=new T.Group();
      mount(actor.mesh,group,actor.glow);
      this.actors.push({group,spec:actor});
      this.root.add(group);
    }
    const water=map.tour?.water;
    if(water!=null) {
      this.water=new ArenaWater(water,spec.floor,spec.haze,map.objects);
      this.root.add(this.water.mesh);
    }
  }

  update(poses:Float32Array,match:MatchView,t:number,players:Float32Array[]) {
    this.bodies.forEach((body,i)=>{
      body.position.fromArray(poses,i*8);
      body.quaternion.fromArray(poses,i*8+3);
      body.visible=poses[i*8+7]===1;
    });
    const tick=match.arenaTick??0;
    for(const {material,starts} of this.lamps) {
      const alert=starts.some(at=>tick<at && tick>=at-180);
      material.emissive.setHex(alert?0xff541b:0);
      material.emissiveIntensity=.32+.22*Math.sin(tick*.21);
    }
    for(const {group,spec} of this.actors) {
      const phase=(t/(spec.period||1))%1;
      const x=spec.loop?phase:Math.sin(phase*2*Math.PI);
      group.position.set(...spec.at);
      if(spec.drift) {
        group.position.x+=x*spec.drift[0]; group.position.y+=x*spec.drift[1]; group.position.z+=x*spec.drift[2];
      }
      if(spec.spin)group.rotation.set(spec.spin[0]*t,spec.spin[1]*t,spec.spin[2]*t);
    }
    this.water?.update(t,players,match.visible,poses);
  }

  dispose() {
    this.root.removeFromParent();
    this.sky?.dispose();
    this.root.traverse(obj=>{
      if(obj instanceof T.Mesh) {obj.geometry.dispose();obj.material.dispose();}
    });
  }
}
