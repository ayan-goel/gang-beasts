import * as T from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {MeshoptDecoder} from 'three/addons/libs/meshopt_decoder.module.js';
import type {FighterSkin} from '../fighter/FighterSkin';
import wardrobeUrl from '../../../../assets/fighters/wardrobe.glb?url';

export const looks = [
  ['Pilot','Sky pilot'],['Bare','Jelly'],['Pond','Frog club'],['Chef','Sous chef'],
  ['DJ','Night DJ'],['Courier','Express'],['Shark','Reef shark'],
] as const;

export async function costumes() {
  const gltf = await new GLTFLoader().setMeshoptDecoder(MeshoptDecoder).loadAsync(wardrobeUrl);
  const cloth=new T.MeshStandardMaterial({vertexColors:true, roughness:.5});
  for (const part of gltf.scene.children) {
    if (part instanceof T.Mesh) {
      part.castShadow=part.receiveShadow=true;
      // Draw over the occluded-player pass so hats do not paint a striped face mask.
      part.renderOrder=3;
      part.material=cloth;
    }
  }
  return gltf.scene;
}

export class Wardrobe {
  private readonly attachments=[new T.Group(),new T.Group()];
  private squash=0;
  private kick=0;
  private lastImpact=-1;
  private lastLanding=-1;
  private readonly deformed=new Float32Array(210);
  private readonly lining = {value: new T.Color()};
  private readonly pieces: T.Object3D[][];

  constructor(private readonly fighter:FighterSkin,closet:T.Group,normal:T.Texture,slot:number) {
    normal.channel=1;
    normal.colorSpace=T.NoColorSpace;
    const clay=fighter.mesh.material as T.MeshStandardMaterial;
    clay.normalMap=normal;
    clay.normalScale.set(.17,.17);
    clay.roughness=.31;
    // Warm the thin edges facing the key light. Restrict the glow to
    // coloured skin so pupils and the dark trim retain their contrast.
    clay.onBeforeCompile = shader => {
      shader.uniforms.lining=this.lining;
      shader.vertexShader='varying vec3 seam;\n'+shader.vertexShader.replace('#include <begin_vertex>',`
        #include <begin_vertex>
        seam=position;
      `);
      shader.fragmentShader='varying vec3 seam; uniform vec3 lining;\n'+shader.fragmentShader.replace('#include <map_fragment>',`
        #include <map_fragment>
        // A subtle printed motif stays on the skin as the torso bends.
        if(vMapUv.x<.0625 && seam.z<-.23 && abs(seam.x)<.18 && lining.g>0.){
          vec2 mark = (seam.xy-vec2(0.,.77))*vec2(1.,1.2);
          float printMask = 1.-smoothstep(.008,.013,abs(length(mark)-.077));
          diffuseColor.rgb=mix(diffuseColor.rgb,lining,.78*printMask);
        }
      `).replace('#include <opaque_fragment>',`
        float rim=pow(1.-max(0.,dot(normal,normalize(vViewPosition))),2.3);
        float scatter=max(diffuseColor.r,max(diffuseColor.g,diffuseColor.b));
        outgoingLight+=rim*scatter*(diffuseColor.rgb*.66+vec3(.29,.11,.055));
        #include <opaque_fragment>
      `);
    };
    this.pieces=looks.map(([name])=>name==='Bare'?[]:['Head','Chest'].map((part,i)=>{
      const obj = closet.getObjectByName(name+part)!.clone();
      obj.renderOrder=3;
      this.attachments[i]!.add(obj);
      return obj;
    }));
    fighter.root.add(...this.attachments);
    this.select(slot);
  }

  select(index:number) {
    this.lining.value.set(['#ffb322','#000000','#87cf4b','#ffeed9','#a269e4','#ffbf38','#315a87'][index]!);
    this.pieces.forEach((outfit,i)=>outfit.forEach(part=>part.visible=i===index));
  }

  react(tick:number,landing:number|undefined,hit?:number) {
    if (tick<this.lastLanding) {this.lastLanding=-1; this.lastImpact=-1;}
    if (landing && landing!==this.lastLanding && tick-landing<8) {
      this.lastLanding=landing;
      this.kick=1.8;
    }
    if (hit && hit!==this.lastImpact) {
      this.lastImpact=hit;
      this.kick=2.7;
    }
  }

  pose(states:Float32Array, blink:number, dt=0) {
    // A damped tissue response belongs to the skin. Never perturb the
    // authoritative contact points or grip joints to sell a visual impact.
    if (this.kick>0) {
      this.squash=this.kick;
      this.kick=0;
    }
    this.squash*=Math.exp(-7*Math.min(.045,dt));
    if(this.squash>.005){
      const t=Math.log(2.7/this.squash)/7;
      const pulse=.042*this.squash*Math.sin(t*31);
      this.deformed.set(states);
      for(let i=0;i<15;i++){
        const k=14*i;
        this.deformed[k+1]=states[k+1]!-(states[k+1]!-states[29]!)*pulse;
        for (const axis of [0,2]) this.deformed[k+axis]=states[k+axis]!+(states[k+axis]!-states[28+axis]!)*pulse*.55;
      }
      states=this.deformed;
    }
    this.fighter.update(states);
    // Physics supplies absolute transforms, while the wardrobe is authored
    // around two body centres. Never inherit another bone's rotation here.
    this.attachments.forEach((obj,i)=>{
      obj.position.fromArray(states,14*i);
      obj.quaternion.fromArray(states,14*i+3);
    });
    const mesh=this.fighter.mesh;
    const lid=mesh.morphTargetDictionary?.ClosedEyes;
    if (lid!==undefined && blink>0) mesh.morphTargetInfluences![lid]=blink;
  }
}
