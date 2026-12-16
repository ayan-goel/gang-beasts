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
import {FrameBudget} from './FrameBudget';
import {Film} from './Film';
import {Wardrobe,costumes} from './Wardrobe';
import {TourStage,palette,stageInfo} from './TourStage';
import {District} from './District';

export class RelayScene {
  // Film supplies its own multisample target. A second MSAA buffer at
  // the canvas increases the cost of both the final pass and the fallback.
  private readonly renderer=createSceneRenderer(false);
  private readonly world=new T.Scene();
  private readonly roof=new T.Scene();
  private readonly bounce=new T.HemisphereLight(0xe7ebff,0xe6a0bd,1.62);
  private readonly observer:ResizeObserver;
  private readonly turns=[0,0];
  private readonly angles=[0,0];
  private venue?:TourStage;
  private requested='';
  private disposed=false;
  private quality='auto';
  private busy=false;
  get loading(){return this.busy;}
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
  private readonly budget=new FrameBudget();
  private readonly manual=import.meta.env.DEV && new URLSearchParams(location.search).has('step');
  private fence:WebGLSync|null=null;
  private resize=()=>{};
  needsRedraw=true;
  onGraphicsChange?: (lost:boolean)=>void;

  static async create(container:HTMLElement,rig:RigDefinition,model:T.Group,map:SkylineMap,players=[{color:0,outfit:0},{color:1,outfit:1}]) {
    const scene = new RelayScene(container,rig,model,players);
    const [{district,normal},closet]=await Promise.all([
      District.load(scene.renderer,scene.roof,map,model.userData.detailed),costumes(),
    ]);
    scene.district=district;
    scene.fighters.forEach((f,i)=>scene.looks.push(new Wardrobe(f,closet,normal,i)));
    players.forEach((player,i)=>scene.choose(i,player.outfit));
    await scene.setArena(map);
    return scene;
  }

  private constructor(container:HTMLElement,rig:RigDefinition,model:T.Group,players:{color:number}[]) {
    this.world.add(this.roof);
    for (const [slot,player] of players.entries()) {
      const color=palette[player.color]!;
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
    this.world.add(this.sun,this.sun.target,this.bounce);
    const fill=new T.DirectionalLight(0xadcfff,1.1);
    fill.position.set(3,4,6);
    this.world.add(fill);
    container.append(r.domElement);
    const resize=this.resize=()=>{
      const w=container.clientWidth,h=container.clientHeight;
      if (!w || !h) return;
      r.setPixelRatio(this.budget.pixelRatio(this.quality,devicePixelRatio,w*h,this.softwareRendering));
      r.setSize(w,h,false);
      this.camera.aspect=w/h;
      this.camera.updateProjectionMatrix();
      this.needsRedraw=true;
    };
    this.observer=new ResizeObserver(resize);
    this.observer.observe(container);
    resize();
    r.domElement.addEventListener('webglcontextlost',()=>{this.fence=null;this.onGraphicsChange?.(true);});
    r.domElement.addEventListener('webglcontextrestored',()=>{this.needsRedraw=true;this.onGraphicsChange?.(false);});
  }

  async setArena(map:SkylineMap) {
    const id=map.id??'skyline';
    if(id===this.requested) return;
    this.requested=id;
    this.busy=true;
    try {
      const next = map.tour ? await TourStage.load(map) : undefined;
      // A reconnect or a second selection may finish before an earlier fetch.
      // Only the newest request owns the render graph and collision probes.
      if(this.disposed || this.requested!==id){next?.dispose();return;}
      this.venue?.dispose();
      this.venue=next;
      this.renderer.domElement.setAttribute('aria-label',stageInfo(id).name+' melee');
      this.roof.visible=!next;
      if(next)this.world.add(next.root);
      const spec=next?.spec;
      this.world.background=next ? next.sky??new T.Color(next.spec.sky) : this.roof.background;
      this.sun.color.set(spec?.sun??'#ffd6a1');
      this.sun.position.set(...(spec?.sunPosition??[-8,10,-6] as [number,number,number]));
      this.bounce.color.set(spec?.fill??'#e7ebff');
      this.bounce.groundColor.set(spec?.floor??'#e6a0bd');
      this.mist.color.set(spec?.haze??'#ffb59f');
      this.groupCamera.setArena(next?.obstacles??this.district.obstacles,map);
      this.needsRedraw=true;
      this.time=0;
    } catch(error) {
      if(this.requested===id)this.requested='';
      throw error;
    } finally {
      if(this.requested===id||this.requested==='')this.busy=false;
    }
  }

  dispose() {
    this.disposed=true;
    this.observer.disconnect();
    this.venue?.dispose();
    for(const f of this.fighters) {f.root.removeFromParent();f.dispose();}
    this.world.traverse(o=>{
      if(o instanceof T.Mesh) {
        o.geometry.dispose();
        for (const m of Array.isArray(o.material)?o.material:[o.material]) {
          m.map?.dispose();m.lightMap?.dispose();m.aoMap?.dispose();m.dispose();
        }
      }
    });
    this.film.dispose();
    this.renderer.domElement.remove();
    this.renderer.dispose();
  }
  setQuality(choice:string) {
    this.quality=choice;
    this.renderer.shadowMap.enabled=this.budget.settings(choice).film;
    this.resize();
    this.needsRedraw=true;
  }
  tint(slot:number,color:number) {this.fighters[slot]!.setKit(palette[color]!,slot);this.needsRedraw=true;}
  spin(slot:number){this.turns[slot]!+=Math.PI*2;this.needsRedraw=true;}

  renderSkyline(players:Float32Array[],props:Float32Array,match:MatchView,dt:number,owner?:Float32Array,follow?:number|null) {
    if(this.busy || (match.mapId && this.requested!==match.mapId)) return false;
    this.adapt(dt);
    this.poses=players;
    this.time+=dt;
    this.fighters.forEach((f,i)=>{
      f.root.visible=!!match.visible[i];
      f.setCondition(match.conditions?.[i]);
      const blink = match.conditions?.[i]==='active' ? Math.max(0,1-Math.abs(((this.time+i*1.3)%3.7)-2)*14) : 0;
      this.looks[i]!.pose(players[i]!,blink,dt);
    });
    if(this.venue) this.venue.update(props,match,this.time,players);
    else this.district.update(props,match,this.time,this.camera,this.budget.step===2);
    const turned=this.groupCamera.update(this.camera,follow!=null && match.visible[follow]?[players[follow]!]:players.filter((_,i)=>match.visible[i]),
      match.phase==='countdown'||match.phase==='match_results',dt,owner);
    this.fx.update(players,Math.min(.1,dt),match.visible,!!this.venue);
    const center = new T.Vector3();
    players.forEach(p => center.add(new T.Vector3().fromArray(p,28)));
    center.multiplyScalar(1/players.length);
    // Move the fog with the camera arm. A fixed range washed out the ring
    // during the full-roof countdown and when players separated.
    const distance=this.camera.position.distanceTo(center);
    this.mist.near=distance+1;
    this.mist.far=distance+54;
    this.present(distance);
    return turned;
  }

  get animatePreview() {
    return !this.softwareRendering && this.budget.settings(this.quality).film;
  }

  private adapt(seconds:number) {
    if (!this.manual && this.quality==='auto' && this.budget.observe(seconds)) this.setQuality('auto');
  }

  private present(distance:number) {
    // Leave simulation and input running while a slower compositor finishes
    // its previous draw. A manual frame must be immediately readable.
    const gl=this.renderer.getContext() as WebGL2RenderingContext;
    if (this.fence) {
      if (gl.clientWaitSync(this.fence,0,0)===gl.TIMEOUT_EXPIRED) return;
      gl.deleteSync(this.fence);
      this.fence=null;
    }
    if (!this.budget.settings(this.quality).film) this.renderer.render(this.world,this.camera);
    else this.film.draw(this.renderer,this.world,this.camera,distance);
    if (!this.manual) this.fence=gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE,0);
    this.needsRedraw=false;
  }

  choose(slot:number,index:number) {
    this.looks[slot]!.select(index);
    this.needsRedraw=true;
  }

  portrait(rig:RigDefinition,props:Float32Array,match:MatchView,dt=0,frameSeconds=0) {
    // The picker deliberately draws at 15 Hz. Measure consecutive animation
    // callbacks so the idle interval never triggers a quality downgrade.
    this.adapt(frameSeconds);
    this.time+=dt;
    // A spin requested after an idle preview must start at the visible angle.
    const turnStep=Math.min(.12,dt)*6.7;
    this.turns.forEach((goal,i)=>this.angles[i]=Math.min(goal,this.angles[i]!+turnStep));
    const width = Math.min(1.6,Math.max(.62,this.camera.aspect*.79));
    const players = this.fighters.map((f,i)=>{
      const pose = new Float32Array(15*14);
      const side=i===0?-1:1;
      const turn = new T.Quaternion().setFromAxisAngle(new T.Vector3(0,1,0),Math.PI-side*.32+this.angles[i]!);
      rig.bodies.forEach((body,j)=>{
        const p=new T.Vector3(...body.position);
        const q = turn.clone();
        if (body.part.endsWith('arm') || body.part.endsWith('hand')) {
          const sign=body.part.startsWith('left')?-1:1;
          const pivot=new T.Vector3(sign*.24,1.06,0);
          const lean=new T.Quaternion().setFromAxisAngle(new T.Vector3(0,0,1),sign*.15);
          p.sub(pivot).applyQuaternion(lean).add(pivot);
          q.multiply(lean);
        }
        p.applyQuaternion(turn).add(new T.Vector3(side*width,.018*Math.sin(this.time*2.4+i),0)).toArray(pose,j*14);
        q.toArray(pose,j*14+3);
      });
      f.root.visible=true;
      f.setCondition();
      this.looks[i]!.pose(pose,0);
      return pose;
    });
    this.camera.position.set(0,1.57,Math.max(4.93,3.55/this.camera.aspect));
    this.camera.lookAt(0,.875,0);
    this.district.update(props,match,this.time,this.camera,!this.budget.settings(this.quality).film);
    this.fx.update(players,0,[true,true]);
    this.present(this.camera.position.z);
    this.needsRedraw ||= this.turns.some((target,i)=>target>this.angles[i]!);
  }

  particleCues(id:number,tick:number,landing:number|undefined,stamina:number,hit?:number) {
    this.fx.cues(id,this.poses[id]!,tick,landing,stamina,hit);
    this.looks[id]!.react(tick,landing,hit);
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
