import * as T from 'three';
import {createSceneRenderer} from '../createSceneRenderer';
import {graphicsDriver,softwareGraphics} from '../skylineQuality';
import {GroupCamera} from '../GroupCamera';
import {FighterSkin} from '../fighter/FighterSkin';
import type {RigDefinition} from '../../game/rigDefinition';
import type {MatchView,SkylineMap} from '../SkylineView';
import type {LandingEvent} from '../../audio/landingSound';
import {recentBreakawayMount} from '../../audio/breakawaySound';
import {Effects} from './Effects';
import {Film} from './Film';
import {Wardrobe,costumes} from './Wardrobe';
import {District} from './District';

export class RelayScene {
  private readonly renderer=createSceneRenderer();
  private readonly world=new T.Scene();
  private readonly mist=new T.Fog(0xffb59e,10,68);
  private readonly camera=new T.PerspectiveCamera(40,1,.06,175);
  private readonly looks:Wardrobe[]=[];
  private readonly fighters:FighterSkin[]=[];
  private readonly sun=new T.DirectionalLight(0xffd6a1,3.35);
  readonly softwareRendering=softwareGraphics(graphicsDriver(this.renderer.getContext()));
  readonly groupCamera:GroupCamera;
  private readonly fx=new Effects(this.world);
  private readonly film=new Film(this.renderer,this.softwareRendering);
  private district!:District;
  private poses:Float32Array[]=[];
  private time=0;
  private slowFrames=0;
  private renderScale=1;
  private resize=()=>{};
  needsRedraw=true;
  onGraphicsChange?: (lost:boolean)=>void;

  static async create(container:HTMLElement,rig:RigDefinition,model:T.Group,map:SkylineMap) {
    const scene = new RelayScene(container,rig,model);
    const [{district,normal},closet]=await Promise.all([
      District.load(scene.renderer,scene.world,map,model.userData.detailed),costumes(),
    ]);
    scene.district=district;
    scene.fighters.forEach((f,i)=>scene.looks.push(new Wardrobe(f,closet,normal,i)));
    scene.groupCamera.setArena(scene.district.obstacles,map);
    return scene;
  }

  private constructor(container:HTMLElement,rig:RigDefinition,model:T.Group) {
    for (const [slot,color] of ['#ff4938','#1591ff'].entries()) {
      const f=new FighterSkin(model,rig,color,slot);
      this.fighters.push(f);
      this.world.add(f.root);
    }
    this.groupCamera=new GroupCamera(rig.bodies,this.fighters[0]!.radii,undefined,true);
    const r=this.renderer;
    this.world.fog=this.mist;
    r.shadowMap.enabled=true;
    r.shadowMap.type=T.PCFSoftShadowMap;
    r.toneMapping=T.ACESFilmicToneMapping;
    r.toneMappingExposure=1.15;
    this.sun.position.set(-8,10,-6);
    this.sun.castShadow=true;
    this.sun.shadow.mapSize.setScalar(this.softwareRendering?1024:2048);
    Object.assign(this.sun.shadow.camera,{left:-15,right:15,top:15,bottom:-15,near:.2,far:42});
    this.sun.shadow.normalBias=.014;
    this.sun.shadow.bias=-.00022;
    this.world.add(this.sun,this.sun.target,new T.HemisphereLight(0xe7ebff,0xe6a0bd,1.62));
    const fill=new T.DirectionalLight(0xadcfff,1.1);
    fill.position.set(3,4,6);
    this.world.add(fill);
    container.append(r.domElement);
    r.domElement.setAttribute('aria-label','Two fighters at the KITE FM transmitter');
    const resize=this.resize=()=>{
      const w=container.clientWidth,h=container.clientHeight;
      if (!w || !h) return;
      r.setPixelRatio(this.renderScale * (this.softwareRendering?Math.min(1,Math.sqrt(1100000/(w*h))):Math.min(1.65,devicePixelRatio)));
      r.setSize(w,h,false);
      this.camera.aspect=w/h;
      this.camera.updateProjectionMatrix();
      this.needsRedraw=true;
    };
    new ResizeObserver(resize).observe(container);
    resize();
    r.domElement.addEventListener('webglcontextlost',()=>this.onGraphicsChange?.(true));
    r.domElement.addEventListener('webglcontextrestored',()=>{this.needsRedraw=true;this.onGraphicsChange?.(false);});
  }

  renderSkyline(players:Float32Array[],props:Float32Array,match:MatchView,dt:number) {
    // Sustained slow frames on a CPU renderer can starve keyboard input.
    // Keep full resolution for paused stills and fixed-step art comparisons.
    if (dt>0 && !import.meta.env.DEV && this.softwareRendering && this.renderScale>0.5) {
      this.slowFrames = dt>.07 ? this.slowFrames+1 : Math.max(0,this.slowFrames-1);
      if (this.slowFrames>=6) {
        this.renderScale=.48;
        this.resize();
      }
    }
    this.poses=players;
    this.time+=dt;
    this.fighters.forEach((f,i)=>{
      f.root.visible=!!match.visible[i];
      f.setCondition(match.conditions?.[i]);
      const blink = match.conditions?.[i]==='active' ? Math.max(0,1-Math.abs(((this.time+i*1.3)%3.7)-2)*14) : 0;
      this.looks[i]!.pose(players[i]!,blink);
    });
    this.district.update(props,match,this.time,this.camera);
    const turned=this.groupCamera.update(this.camera,players.filter((_,i)=>match.visible[i]),
      match.phase==='countdown'||match.phase==='match_results',dt);
    this.fx.update(players,Math.min(.1,dt),match.visible);
    const center = new T.Vector3();
    players.forEach(p => center.add(new T.Vector3().fromArray(p,28)));
    center.multiplyScalar(1/players.length);
    // Move the fog with the camera arm. A fixed range washed out the ring
    // during the full-roof countdown and when players separated.
    const distance=this.camera.position.distanceTo(center);
    this.mist.near=distance+1;
    this.mist.far=distance+54;
    this.film.draw(this.renderer,this.world,this.camera,distance);
    this.needsRedraw=false;
    return turned;
  }

  choose(slot:number,index:number) {
    this.looks[slot]!.select(index);
    this.needsRedraw=true;
  }

  portrait(rig:RigDefinition,props:Float32Array,match:MatchView) {
    const width = Math.min(1.6,Math.max(.62,this.camera.aspect*.79));
    const players = this.fighters.map((f,i)=>{
      const pose = new Float32Array(15*14);
      const side=i===0?-1:1;
      const turn = new T.Quaternion().setFromAxisAngle(new T.Vector3(0,1,0),Math.PI-side*.32);
      rig.bodies.forEach((body,j)=>{
        const p=new T.Vector3(...body.position);
        const q = turn.clone();
        if (body.part.endsWith('arm') || body.part.endsWith('hand')) {
          const sign=body.part.startsWith('left')?-1:1;
          const pivot=new T.Vector3(sign*.24,1.06,0);
          const lean=new T.Quaternion().setFromAxisAngle(new T.Vector3(0,0,1),sign*.29);
          p.sub(pivot).applyQuaternion(lean).add(pivot);
          q.multiply(lean);
        }
        p.applyQuaternion(turn).add(new T.Vector3(side*width,0,0)).toArray(pose,j*14);
        q.toArray(pose,j*14+3);
      });
      f.root.visible=true;
      f.setCondition();
      this.looks[i]!.pose(pose,0);
      return pose;
    });
    this.camera.position.set(0,1.57,Math.max(4.93,3.55/this.camera.aspect));
    this.camera.lookAt(0,.875,0);
    this.district.update(props,match,0,this.camera);
    this.fx.update(players,0,[true,true]);
    this.film.draw(this.renderer,this.world,this.camera,this.camera.position.z);
    this.needsRedraw=false;
  }

  particleCues(id:number,tick:number,landing:number|undefined,stamina:number,hit?:number) {
    this.fx.cues(id,this.poses[id]!,tick,landing,stamina,hit);
  }

  private sound(position:T.Vector3) {
    return {distance:position.distanceTo(this.camera.position),pan:T.MathUtils.clamp(position.project(this.camera).x,-1,1)};
  }
  impactSources(conditions:{health:number;footstep?:number;landing?:LandingEvent}[],tick:number) {
    return this.poses.map((p,i)=>{
      const {health,footstep,landing}=conditions[i]!;
      return {...this.sound(new T.Vector3().fromArray(p,28)),health,
        footstep:footstep && tick-footstep<=12?footstep:undefined,
        landing:landing && tick-landing.tick<=12?landing:undefined};
    });
  }
  breakawaySource(map:Parameters<typeof recentBreakawayMount>[0],tick:number) {
    const mount=recentBreakawayMount(map,tick);
    return mount && this.sound(new T.Vector3(...mount));
  }
}
