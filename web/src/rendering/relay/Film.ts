import * as T from 'three';

// One depth buffer feeds contact shading, focus and highlight diffusion.
// Keeping them in one pass avoids three extra full-resolution colour targets.
export class Film {
  private readonly buffer: T.WebGLRenderTarget;
  private readonly quad = new T.Scene();
  private readonly lens = new T.OrthographicCamera(-1,1,1,-1,0,1);
  private readonly pixel = new T.Vector2();
  private readonly focus = {value:10};

  constructor(renderer:T.WebGLRenderer, software:boolean) {
    const hdr = renderer.extensions.has('EXT_color_buffer_float');
    this.buffer = new T.WebGLRenderTarget(1,1,{
      type:hdr ? T.HalfFloatType : T.UnsignedByteType, samples:software?0:2,
      depthTexture:new T.DepthTexture(1,1,T.UnsignedIntType),
    });
    const material=new T.ShaderMaterial({
      depthTest:false,depthWrite:false,
      uniforms:{picture:{value:this.buffer.texture},depth:{value:this.buffer.depthTexture},
        pixel:{value:this.pixel},focus:this.focus},
      vertexShader:`varying vec2 pos;
        void main(){pos=uv;gl_Position=vec4(position.xy,0.,1.);}`,
      fragmentShader:`varying vec2 pos;
        uniform sampler2D picture,depth;
        uniform vec2 pixel;
        uniform float focus;
        float dist(vec2 uv) {
          return .06 / (1.0-texture2D(depth,uv).r*(1.-.06/175.));
        }
        void main(){
          float z=dist(pos);
          vec3 base=texture2D(picture,pos).rgb;
          vec3 blurred=vec3(0.),bright=vec3(0.);
          float occ=0.;
          // Paired depth taps cancel the slope of flat surfaces. Reject
          // discontinuities wider than an arm to avoid halos around players.
          for (int i=0;i<6;i++){
            float a=(float(i)+.25)*.523599;
            vec2 d=vec2(cos(a),sin(a))*pixel;
            vec2 o=d*clamp(43./z,2.,12.);
            float l=z-dist(pos-o),r=z-dist(pos+o);
            float bias=.006+.001*z;
            occ+=smoothstep(bias,bias+.085,(l+r)*.5)*(1.-smoothstep(.16,.55,max(abs(l),abs(r))));
            vec3 c=texture2D(picture,pos+d*2.).rgb+texture2D(picture,pos-d*2.).rgb;
            blurred+=c;
            bright+=max(vec3(0.),c-vec3(1.8))*.25;
            bright+=max(vec3(0.),texture2D(picture,pos+d*6.).rgb-vec3(1.));
            bright+=max(vec3(0.),texture2D(picture,pos-d*6.).rgb-vec3(1.));
          }
          float farBlur=.78*smoothstep(focus+4.,focus+24.,z);
          vec3 c=mix(base,blurred/12.,farBlur);
          c*=1.-.35*occ/6.;
          c+=bright*.014;
          float y=dot(c,vec3(.2126,.7152,.0722));
          c=mix(vec3(y),c,1.09);
          c+=vec3(.013,.003,.024)*(1.-smoothstep(.0,.32,y));
          c*=1.-.35*dot(pos-.5,pos-.5);
          gl_FragColor=vec4(max(c,vec3(0.)),1.);
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
        }`,
    });
    this.quad.add(new T.Mesh(new T.PlaneGeometry(2,2),material));
  }
  dispose(){
    this.buffer.dispose();
    this.quad.traverse(o=>{if(o instanceof T.Mesh){o.geometry.dispose();o.material.dispose();}});
  }
  draw(renderer:T.WebGLRenderer,scene:T.Scene,camera:T.Camera,distance:number) {
    renderer.getDrawingBufferSize(this.pixel);
    this.buffer.setSize(this.pixel.x,this.pixel.y);
    this.pixel.set(1/this.pixel.x,1/this.pixel.y);
    this.focus.value=distance;
    renderer.setRenderTarget(this.buffer);
    renderer.render(scene,camera);
    renderer.setRenderTarget(null);
    renderer.render(this.quad,this.lens);
  }
}
