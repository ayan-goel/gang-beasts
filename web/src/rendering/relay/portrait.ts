import {Euler, Quaternion, Vector3} from 'three';

const shoulderZ=new Vector3(0,0,1);

// These poses belong only to the wardrobe. During play all fifteen transforms
// come straight from the physical rig, including the points used to grab.
export function poseArm(name:string,part:string,clock:number,p:Vector3,q:Quaternion) {
  const side=part.startsWith('left')?-1:1;
  const breath=.045*Math.sin(clock*2.5+side*.32);
  let upper=.18+breath, fore=.09+breath, pitch=.24;
  if(name==='Valentine' && side<0) {
    upper=.76+breath;
    fore=-.54;
    pitch=.42;
  } else if(name==='Knit' && side>0) {
    upper=1.98+breath;
    fore=3.35+.23*Math.sin(clock*4.5);
    pitch=.34;
  } else if(name==='Notes'){
    upper=1.34+breath;
    fore=3.82+breath;
    pitch=.18;
  } else if(name==='Cherub'){
    upper=2.58+breath;
    fore=2.91+breath;
    pitch=.13;
  } else if(name==='Violet'){
    upper=.57+breath;
    fore=1.02+breath;
  }
  const joint=new Vector3(.24*side,1.06,0);
  const elbow=new Vector3(.27*side,.78,0);
  const swing=new Quaternion().setFromAxisAngle(shoulderZ,side*upper);
  // Rotate the elbow with its parent before placing the wrist. Applying
  // independent rotations around the origin separates the skin at the bend.
  if(part.endsWith('upper_arm')){
    p.sub(joint).applyQuaternion(swing).add(joint);
    q.multiply(swing);
  } else {
    const curl=new Quaternion().setFromEuler(new Euler(pitch,0,side*fore,'ZXY'));
    p.sub(elbow).applyQuaternion(curl).add(elbow.sub(joint).applyQuaternion(swing).add(joint));
    q.multiply(curl);
  }
}
