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
