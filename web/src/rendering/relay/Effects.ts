import * as T from 'three';

type Pose = Float32Array;
const root = 28;
const size = 80;

function contactShadow() {
  const mat = new T.ShaderMaterial({
    transparent:true,depthWrite:false,uniforms:{opacity:{value:.5}},
    vertexShader:`varying vec2 st;
      void main(){st=uv*2.-1.;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
    fragmentShader:`varying vec2 st;uniform float opacity;
      void main(){gl_FragColor=vec4(.013,.006,.046,opacity*pow(max(0.,1.-dot(st,st)),2.));}`,
  });
  const mesh = new T.Mesh(new T.PlaneGeometry(1,1),mat);
  mesh.rotation.x=-Math.PI/2;
  return mesh;
}

export class Effects {
  private readonly shadows = Array.from({length:24},contactShadow);
  private readonly dust = new T.InstancedMesh(new T.IcosahedronGeometry(1,0),
    new T.MeshBasicMaterial({toneMapped:false}),size);
  private readonly motes = Array.from({length:size},()=>({
    point:new T.Vector3(),velocity:new T.Vector3(),life:0,scale:0,color:new T.Color(),
  }));
  private cursor=0;
  private readonly matrix=new T.Matrix4();
  private readonly lastLanding=Array<number>(8).fill(-1);
  private readonly lastHit=Array<number>(8).fill(-1);
  private readonly tired=Array<boolean>(8).fill(false);
  private readonly wet=Array<boolean>(8).fill(false);

  constructor(scene:T.Scene) {
    this.dust.frustumCulled=false;
    this.dust.count=0;
    scene.add(...this.shadows,this.dust);
  }

  private burst(p:Pose,offset:number,count:number,color:number,power:number) {
    for (let i=0;i<count;i++) {
      const m = this.motes[this.cursor++%size]!;
      const a=i*2.4+this.cursor*.06;
      m.point.fromArray(p,offset);
      m.life=.24+(i%5)*.042;
      m.velocity.set(Math.cos(a)*power,.68+(i%4)*.39,Math.sin(a)*power);
      m.color.setHex(i%3 ? color : 0xfff3ca);
      m.scale=.035+(i%4)*.016;
    }
  }

  update(poses:Pose[],seconds:number,visible:readonly boolean[], moving=false) {
    for(const shadow of this.shadows)shadow.visible=false;
    poses.forEach((pose,id)=>{
      // The visible stumps swing above an invisible rolling support. Anchor
      // ambient contact at the deck and let the dynamic shadow show the pose.
      [root,13*14,14*14].forEach((index,i)=>{
        const s=this.shadows[id*3+i]!;
        const x=pose[index]!, y=pose[index+1]!, z=pose[index+2]!;
        s.visible=!moving && !!visible[id] && Math.abs(x)<9.92 && Math.abs(z)<9.92 && y>-.02;
        s.position.set(x,.029+i*.001,z);
        s.scale.setScalar(i===0 ? 1.35 : .54);
        s.material.uniforms.opacity!.value=i===0 ? .39*Math.min(1,.6/Math.max(y,.01)) : .52*Math.max(0,1-y*2.4);
      });
    });
    let n=0;
    for (const m of this.motes) {
      m.life-=seconds;
      if (m.life<=0) continue;
      m.velocity.y-=seconds*4.2;
      m.point.addScaledVector(m.velocity,seconds);
      const r=m.scale*Math.min(m.life*6,1);
      this.dust.setMatrixAt(n,this.matrix.makeScale(r,r,r).setPosition(m.point));
      this.dust.setColorAt(n++,m.color);
    }
    this.dust.count=n;
    this.dust.instanceMatrix.needsUpdate=true;
    if (this.dust.instanceColor) this.dust.instanceColor.needsUpdate=true;
  }

  cues(id:number,p:Pose,tick:number,landing:number|undefined,stamina:number,hit?:number) {
    // Only entering a wet patch sprays droplets. A stationary player
    // standing in the puddle should not emit a continuous fountain.
    const inWater = p[29]!<.75 && p[29]!>.1 && [[-3.38,-3.63,1.25,.52],[4.74,1.64,.93,.47],
      [-6.13,3.24,.85,.6],[1.32,6.21,1.36,.53]].some(([x,z,w,h])=>
        Math.hypot((p[28]!-x!)/w!,(p[30]!-z!)/h!)<1);
    if (inWater && !this.wet[id]) this.burst(p,13*14,12,0x8aefff,1.3);
    this.wet[id]=inWater;
    if (landing && landing!==this.lastLanding[id] && tick-landing<10) {
      this.lastLanding[id]=landing;
      this.burst(p,13*14,10,0xffddac,1.26);
    }
    if (hit && hit!==this.lastHit[id]) {
      this.lastHit[id]=hit;
      this.burst(p,0,13,0xffa133,2.1);
    }
    if (stamina<25 && !this.tired[id]) this.burst(p,0,6,0x5ceaff,1.3);
    this.tired[id]=stamina<25;
  }
}
