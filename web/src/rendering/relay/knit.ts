// Print in bind coordinates so a turning arm keeps its cuff and the heart
// pattern stretches with the fabric instead of sliding through world space.
export const fabricVertex = `
  seam=position;
  // The thumb crosses the waist in the bind pose. Use bone weights so
  // clothing cannot spill onto the hands as the arms swing.
  armWeight=dot(skinWeight,step(vec4(2.5),skinIndex)*(vec4(1.)-step(vec4(8.5),skinIndex)));
  if(uv.x<.0625){
    float bottom=1.-smoothstep(.51,.56,position.y);
    if((costume==1. || costume==4.) && armWeight<.5){
      float leg=smoothstep(.21,.30,position.y)*bottom;
      transformed.x+=(position.x-sign(position.x)*.135)*leg*.27;
      transformed.z+=position.z*leg*.27;
    }
    if(costume==2. || costume==3.){
      float jersey=smoothstep(.48,.525,position.y)*(1.-smoothstep(1.,1.06,position.y));
      transformed+=normal*.015*jersey;
    }
  }
`;

export const fabricFragment = `
float heart(vec2 v) {
  v.y -= .64*sqrt(abs(v.x));
  float d = length(v*vec2(1.,1.15));
  return 1.-smoothstep(.84,1.,d);
}
float repeatHeart(vec2 uv) {
  uv.x+=.5*mod(floor(uv.y),2.);
  return heart((fract(uv)-vec2(.50,.58))*3.5);
}
vec3 paintCloth(vec3 skin,vec3 p) {
  float y=p.y;
  float x=abs(p.x);
  float grain=sin(81.*p.y+sin(122.*p.x))*sin(69.*p.z+cos(45.*p.y));
  skin*=.965+.035*grain;
  float middle=1.-smoothstep(.18,.55,armWeight);
  float sleeve=1.-middle;
  float shorts=smoothstep(.228,.244,y)*(1.-smoothstep(.566,.576,y))*middle;
  if (costume==1.){
    vec3 fabric=mix(vec3(1.,.88,.78),vec3(.94,.14,.35),repeatHeart(p.xy*14.));
    if(y>.53)fabric=vec3(.54,.046,.135)*(.95+.14*sin(400.*p.x));
    return mix(skin,fabric,shorts);
  }
  if(costume==4.){
    vec3 cloth=mix(vec3(.74,.605,.33),vec3(.96,.83,.54),smoothstep(-.16,-.138,p.x));
    return mix(skin,cloth,shorts);
  }
  if(costume==5.){
    return mix(skin,vec3(.006,.12,.013),smoothstep(.076,.12,y)*(1.-smoothstep(1.,1.06,y)));
  }
  if(costume==2. || costume==3.){
    float hem=.518+.016*sleeve;
    float jersey=smoothstep(hem-.009,hem,y)*(1.-smoothstep(1.044,1.056,y));
    vec3 yarn;
    if(costume==2.){
      float badge=heart((p.xy-vec2(0.,.775))*vec2(6.35,7.5))*step(p.z,-.105);
      float elbow=heart(vec2(x-.309,y-.725)*17.)*step(p.z,0.)*sleeve;
      yarn=mix(vec3(.042,.122,.269),vec3(.27,.014,.017),max(badge,elbow));
    }else{
      float printMask=repeatHeart(p.xy*9.2);
      yarn=mix(vec3(.51,.495,.027),vec3(.62,.024,.016),printMask);
    }
    if(y-hem<.048)yarn=lining*mix(.22,1.,step(.032,y-hem));
    float thread=sin(421.*y)*sin(360.*p.x+2.*sin(88.*y));
    return mix(skin,yarn*(.94+.055*thread),jersey);
  }
  return skin;
}
`;
