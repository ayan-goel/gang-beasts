import {fabricVertex,fabricFragment} from './knit';
import * as T from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {MeshoptDecoder} from 'three/addons/libs/meshopt_decoder.module.js';
import type {FighterSkin} from '../fighter/FighterSkin';
import wardrobeUrl from '../../../../assets/fighters/wardrobe.glb?url';

// The first seven indices are already in use. Keep the colour with its
// label and mesh so a new look cannot shift another player's motif.
export const looks = [
  ['Pilot', 'Sky pilot', '#ffb322'],
  ['Bare', 'Jelly', '#000000'],
  ['Pond', 'Frog club', '#87cf4b'],
  ['Chef', 'Sous chef', '#ffeed9'],
  ['DJ', 'Night DJ', '#a269e4'],
  ['Courier', 'Express', '#ffbf38'],
  ['Shark', 'Reef shark', '#315a87'],
  ['Beacon', 'High vis', '#ffce3c'],
  ['Purr', 'Alley cat', '#f6bc39'],
  ['Cactus', 'Prickles', '#9ce962'],
  ['Orbit', 'Moonwalk', '#fef3dd'],
  ['Beret', 'Gallery', '#ff6f89'],
  ['Saucer', 'Visitors', '#4decac'],
  ['Rally', 'Match ace', '#ecff62'],
  ['Spell', 'Moon hex', '#ffcc53'],
  ['Ski', 'Powder', '#eeedd2'],
  ['Donut', 'Glazed', '#ff8ee1'],
  ['Captain', 'Skipper', '#fdf0cc'],
  ['Antler', 'Snow deer', '#ffd97e'],
  ['Fizz', 'Soda pop', '#5ef6dc'],
  ['Octo', 'Inky', '#f38ccc'],
  ['Royal', 'Royal', '#ffd251'],
  ['Bloom', 'Bloom', '#ffde58'],
  ['Clockwork', 'Wind-up', '#51e3ed'],
  ['Valentine', 'Heartbreaker', '#e33c65'],
  ['Knit', 'Heart knit', '#9cc3f4'],
  ['Notes', 'Love notes', '#ffde38'],
  ['Cherub', 'Cherub', '#ffdc33'],
  ['Violet', 'Violet', '#b126ee'],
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
  private selected = -1;
  private readonly costume={value:0};

  constructor(private readonly fighter:FighterSkin,private readonly closet:T.Group,normal:T.Texture,slot:number) {
    normal.channel=1;
    normal.colorSpace=T.NoColorSpace;
    const clay=fighter.mesh.material as T.MeshStandardMaterial;
    clay.normalMap=normal;
    clay.normalScale.set(.30,.30);
    clay.roughness=.66;
    // Warm the thin edges facing the key light. Restrict the glow to
    // coloured skin so the eyes and fabric trim retain their contrast.
    clay.onBeforeCompile = shader => {
      shader.uniforms.lining=this.lining;
      shader.uniforms.costume=this.costume;
      shader.vertexShader='varying vec3 seam; varying float armWeight; uniform float costume;\n'+shader.vertexShader.replace('#include <begin_vertex>',`
        #include <begin_vertex>
        ${fabricVertex}
      `);
      shader.fragmentShader='varying vec3 seam; varying float armWeight; uniform vec3 lining; uniform float costume;\n'+fabricFragment+shader.fragmentShader.replace('#include <map_fragment>',`
        #include <map_fragment>
        // A subtle printed motif stays on the skin as the torso bends.
        if(vMapUv.x<.0625 && costume>0.){diffuseColor.rgb=paintCloth(diffuseColor.rgb,seam);}
        else if(vMapUv.x<.0625 && seam.z<-.174 && abs(seam.x)<.18 && lining.g>0.){
          vec2 mark = (seam.xy-vec2(0.,.77))*vec2(1.,1.2);
          float printMask = 1.-smoothstep(.008,.013,abs(length(mark)-.077));
          diffuseColor.rgb=mix(diffuseColor.rgb,lining,.78*printMask);
        }
      `).replace('#include <opaque_fragment>',`
        float rim=pow(1.-max(0.,dot(normal,normalize(vViewPosition))),2.3);
        float scatter=max(diffuseColor.r,max(diffuseColor.g,diffuseColor.b));
        outgoingLight+=rim*scatter*(diffuseColor.rgb*.37+vec3(.14,.05,.03));
        #include <opaque_fragment>
      `);
    };
    fighter.root.add(...this.attachments);
    this.select(slot);
  }

  get name() {return looks[this.selected]![0];}

  select(index:number) {
    // Keep only the two active meshes in each fighter's scene graph.
    // Clones share geometry and materials, but never another player's pose.
    const choice = looks[index] ? index : 1;
    if (choice === this.selected) return;
    const [name,,color] = looks[choice]!;
    this.lining.value.set(color);
    this.costume.value=Math.max(0,choice-23);
    this.attachments.forEach((anchor,i) => {
      anchor.clear();
      if (name === 'Bare') return;
      const part = name + (i === 0 ? 'Head' : 'Chest');
      const source = this.closet.getObjectByName(part);
      if (!source) throw new Error('Missing wardrobe mesh ' + part);
      anchor.add(source.clone());
    });
    this.selected = choice;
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
