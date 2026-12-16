import {expect,it} from 'vitest';
import {FrameBudget} from './FrameBudget';

it('responds to sustained stalls even if the graphics driver reports a hardware GPU',()=>{
  const budget=new FrameBudget();
  budget.observe(1.4);
  expect(budget.step).toBe(0);
  budget.observe(.8);
  budget.observe(.9);
  expect(budget.step).toBe(2);
  for(let i=0;i<180;i++) budget.observe(1/60);
  expect(budget.step).toBe(2);
  for(let i=0;i<400;i++) budget.observe(1/60);
  expect(budget.step).toBe(1);
});

it('keeps slow portraits and matches at the same budget when returning to auto',()=>{
  const budget=new FrameBudget();
  for(let i=0;i<3;i++) budget.observe(.5);
  expect(budget.settings('auto')).toEqual({scale:.43,film:false});
  expect(budget.settings('high')).toEqual({scale:1,film:true});
  expect(budget.settings('low')).toEqual({scale:.52,film:false});
  expect(budget.settings('auto')).toEqual({scale:.43,film:false});
});

it('limits the first auto frame on high-density screens without reducing explicit high detail',()=>{
  const budget=new FrameBudget();
  expect(budget.pixelRatio('auto',2,3840*2160,false)**2*3840*2160).toBeCloseTo(1600000);
  expect(budget.pixelRatio('high',2,3840*2160,false)).toBe(1.65);
  expect(budget.pixelRatio('auto',1,1280*720,false)).toBe(1);
});
