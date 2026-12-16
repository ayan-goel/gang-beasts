import * as T from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {MeshoptDecoder} from 'three/addons/libs/meshopt_decoder.module.js';
import {KTX2Loader} from 'three/addons/loaders/KTX2Loader.js';
import fullNormal from '../../../../assets/fighters/sprout.ktx2?url';
import lightNormal from '../../../../assets/fighters/sprout-light.ktx2?url';
import districtUrl from '../../../../assets/maps/relay/district.glb?url';
import enamelUrl from '../../../../assets/maps/relay/enamel.ktx2?url';
import shadowUrl from '../../../../assets/maps/relay/occlusion.ktx2?url';
import lightUrl from '../../../../assets/maps/relay/sunset.ktx2?url';
import skyUrl from '../../../../assets/maps/relay/dusk.webp?url';
import decoderJs from 'three/addons/libs/basis/basis_transcoder.js?url';
import decoderWasm from 'three/addons/libs/basis/basis_transcoder.wasm?url';
import type {SkylineMap, MatchView} from '../SkylineView';
import {CameraObstacles} from '../CameraObstacles';

const names = {deck:'Deck', panel:'Bridge', crate:'Case', vent:'Cooler'};
const living = ['Train','Traffic','Gull','Jib'];

export class District {
  readonly obstacles = new CameraObstacles();
  private readonly bodies: T.Group[] = [];
  private readonly bridge: T.MeshStandardMaterial[] = [];
  private readonly actors = new Map<string,T.Group>();
  private readonly birds: T.Group[] = [];
  private readonly background: T.Texture;
  private readonly trim:T.Object3D[]=[];
  private readonly far: T.Object3D[] = [];

  static async load(renderer:T.WebGLRenderer, scene:T.Scene, map:SkylineMap, detailed:boolean) {
    // Redirect both transcoder files through Vite so production hashes and
    // the development server resolve the same decoder without a CDN.
    const manager = new T.LoadingManager().setURLModifier(url => {
      if (url === 'basis_transcoder.js') return decoderJs;
      if (url === 'basis_transcoder.wasm') return decoderWasm;
      return url;
    });
    const ktx = new KTX2Loader(manager).setWorkerLimit(2).detectSupport(renderer);
    const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);
    try {
      const [model,sky,enamel,ao,light,normal] = await Promise.all([
        loader.loadAsync(districtUrl), new T.TextureLoader().loadAsync(skyUrl),
        ktx.loadAsync(enamelUrl),ktx.loadAsync(shadowUrl),ktx.loadAsync(lightUrl),ktx.loadAsync(detailed?fullNormal:lightNormal),
      ]);
      return {district:new District(scene,map,model.scene,sky,enamel,ao,light),normal};
    } finally { ktx.dispose(); }
  }

  private constructor(scene:T.Scene,map:SkylineMap,model:T.Group,sky:T.Texture,enamel:T.Texture,ao:T.Texture,light:T.Texture) {
    this.background = sky;
    sky.colorSpace = T.SRGBColorSpace;
    scene.background = sky;

    const props = new Map<string,T.Mesh>();
    for (const piece of [...model.children]) {
      if (!(piece instanceof T.Mesh)) continue;
      const name = piece.name;
      const glow = name === 'Lights' || name === 'WindowLight';
      const lit = new T.MeshStandardMaterial({vertexColors:true,
        metalness:name === 'Paint' ? .03 : .16, roughness:name === 'Paint' ? .83 : .48});
      piece.material = glow ? new T.MeshBasicMaterial({vertexColors:true, color:new T.Color().setScalar(name==='Lights' ? 3.4 : 1.45)}) : lit;
      if (name==='Rain') {
        lit.transparent=true;
        lit.opacity=.58;
        lit.roughness=.08;
        lit.depthWrite=false;
        lit.onBeforeCompile=shader=>{
          shader.fragmentShader=shader.fragmentShader.replace('#include <opaque_fragment>',`
            float horizon = pow(1.-abs(dot(normal,normalize(vViewPosition))),3.);
            outgoingLight=mix(outgoingLight,vec3(1.15,.64,.48),horizon);
            #include <opaque_fragment>
          `);
        };
      }
      piece.receiveShadow = true;
      piece.castShadow = ['Cooler','Case','Bridge','Studio','Mast','Tanks','Garden'].includes(name);
      if (Object.values(names).includes(name)) { props.set(name,piece); continue; }
      if (living.includes(name)) {
        // Meshopt stores the quantisation transform on the mesh node. Animate
        // its parent so the decoder's scale and offset stay intact.
        const actor = new T.Group();
        actor.add(piece);
        this.actors.set(name,actor);
        if (name !== 'Gull') scene.add(actor);
        continue;
      }
      if (['Garden','Wires','Steam'].includes(name)) this.far.push(piece);
      if (['Distant','WindowLight','Guard','Steam','Mast'].includes(name)) this.trim.push(piece);
      scene.add(piece);
    }
    this.obstacles.fixed(map.foundation.center,map.foundation.half);
    for (const body of map.objects) {
      const {kind,id,center,half} = body;
      const mesh = props.get(names[kind])!.clone();
      const parent = new T.Group();
      parent.add(mesh);
      parent.position.set(...center);
      if (kind === 'deck') mesh.position.y -= center[1];
      if (kind === 'crate') parent.scale.set(half[0]*2,half[1]/.55,half[2]*2);
      if (kind === 'panel') {
        const mat = (mesh.material as T.MeshStandardMaterial).clone();
        mesh.material = mat;
        this.bridge[id] = mat;
      }
      this.bodies.push(parent);
      this.obstacles.add(half,parent);
      scene.add(parent);
    }
    for (const map of [enamel,ao,light]) { map.anisotropy=4; map.colorSpace=T.SRGBColorSpace; }
    const deck = new T.Mesh(new T.PlaneGeometry(19.88,19.88),
      new T.MeshStandardMaterial({map:enamel,aoMap:ao,aoMapIntensity:.82,lightMap:light,lightMapIntensity:.55,
        roughness:.61,metalness:.14}));
    deck.rotation.x=-Math.PI/2;
    deck.receiveShadow=true;
    scene.add(deck);
    for (let i=0;i<9;i++) {
      const bird = this.actors.get('Gull')!.clone();
      bird.scale.setScalar(.62+i%3*.19);
      this.birds.push(bird);
      scene.add(bird);
    }
  }

  update(poses:Float32Array,match:MatchView,time:number,camera:T.PerspectiveCamera,low=false) {
    for (const [i,obj] of this.bodies.entries()) {
      obj.position.fromArray(poses,i*8);
      obj.quaternion.fromArray(poses,i*8+3);
      obj.visible=poses[i*8+7]===1;
    }
    this.bridge[8]!.emissive.setHex(match.hazard==='west_warning'?0xff4021:0);
    this.bridge[9]!.emissive.setHex(match.hazard==='east_warning'?0xff4021:0);
    const crane=this.actors.get('Jib')!;
    crane.position.set(14,5,-25);
    crane.rotation.y=.45*Math.sin(time*.2);
    this.actors.get('Train')!.position.set((time*5.8+39)%92-46,-1.15,-18);
    this.actors.get('Traffic')!.position.set(15,-7.5,(time*9+5)%52-26);
    for (const [i,bird] of this.birds.entries()) {
      const angle=time*.12+i*.085;
      bird.position.set(Math.cos(angle)*24-10,5+Math.sin(angle*6+i)*.65+(i%3)*.46,Math.sin(angle)*10-19);
      bird.rotation.y=-angle;
      bird.scale.y=.65+.46*Math.sin(time*6+i);
    }
    for (const part of this.far) part.visible=camera.position.y<26 && (!low || part.name==='Wires');
    for (const part of this.trim) part.visible=!low;
    const width = Math.min(1,camera.aspect/1.5);
    this.background.repeat.set(width,.78);
    this.background.offset.set((1-width)/2,.03);
  }
}
