import * as T from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {MeshoptDecoder} from 'three/addons/libs/meshopt_decoder.module.js';
import type {FighterSkin} from '../fighter/FighterSkin';
import wardrobeUrl from '../../../../assets/fighters/wardrobe.glb?url';

export const looks = [
  ['Pilot','Sky pilot'],['Pond','Frog club'],['Chef','Sous chef'],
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
  private readonly lining = {value: new T.Color()};
  private readonly pieces: T.Object3D[][];

  constructor(private readonly fighter:FighterSkin,closet:T.Group,normal:T.Texture,slot:number) {
    normal.channel=1;
    normal.colorSpace=T.NoColorSpace;
    const clay=fighter.mesh.material as T.MeshStandardMaterial;
    clay.normalMap=normal;
    clay.normalScale.set(.45,.45);
    clay.roughness=.36;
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
        if(vMapUv.x<.0625 && seam.y<1.01){
          float trunk=1.-smoothstep(.252,.268,abs(seam.x));
          float jacket=smoothstep(.608,.616,seam.y)*trunk;
          float cuff=1.-smoothstep(.016,.022,abs(seam.y-.708));
          float band=1.-smoothstep(.023,.028,abs(seam.y-.643));
          diffuseColor.rgb=mix(diffuseColor.rgb,lining,.29*jacket);
          diffuseColor.rgb=mix(diffuseColor.rgb,lining,max(cuff*(1.-trunk),band*trunk));
        }
      `).replace('#include <opaque_fragment>',`
        float rim=pow(1.-max(0.,dot(normal,normalize(vViewPosition))),2.3);
        float scatter=max(diffuseColor.r,max(diffuseColor.g,diffuseColor.b));
        outgoingLight+=rim*scatter*(diffuseColor.rgb*.66+vec3(.29,.11,.055));
        #include <opaque_fragment>
      `);
    };
    this.pieces=looks.map(([name])=>['Head','Chest'].map((part,i)=>{
      const obj = closet.getObjectByName(name+part)!.clone();
      obj.renderOrder=3;
      this.attachments[i]!.add(obj);
      return obj;
    }));
    fighter.root.add(...this.attachments);
    this.select(slot);
  }

  select(index:number) {
    this.lining.value.set(['#ffb322','#87cf4b','#ffeed9','#a269e4','#ffbf38','#315a87'][index]!);
    this.pieces.forEach((outfit,i)=>outfit.forEach(part=>part.visible=i===index));
  }

  pose(states:Float32Array, blink:number) {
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
