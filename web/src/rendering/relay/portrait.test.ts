import {expect,it} from 'vitest';
import {Quaternion,Vector3} from 'three';
import {poseArm} from './portrait';

it('keeps every preview wrist connected through the shoulder and elbow during a spin',()=>{
  for(const look of ['Valentine','Knit','Notes','Cherub','Violet','Bare']){
    for(const side of [-1,1]){
      const pose=(part:string,y:number)=>{
        const p=new Vector3(side*.27,y,0);
        const q=new Quaternion();
        poseArm(look,(side===1?'right_':'left_')+part,1.23,p,q);
        return {p,q};
      };
      const upper=pose('upper_arm',.92);
      const fore=pose('forearm',.64);
      const wrist=pose('hand',.43);
      const elbowFromUpper=upper.p.clone().add(new Vector3(0,-.14,0).applyQuaternion(upper.q));
      const elbowFromFore=fore.p.clone().add(new Vector3(0,.14,0).applyQuaternion(fore.q));
      expect(elbowFromUpper.distanceTo(elbowFromFore)).toBeLessThan(1e-6);
      expect(wrist.p.distanceTo(fore.p)).toBeCloseTo(.21,6);
      expect(wrist.q.angleTo(fore.q)).toBeLessThan(1e-6);
    }
  }
});
