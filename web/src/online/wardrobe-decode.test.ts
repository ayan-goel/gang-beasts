import {it,expect} from 'vitest';
import {MatchFeed} from './MatchFeed';

it('decodes Jelly tints and costumes while rejecting invalid outfit IDs',()=>{
  const join=(style:number)=>new MatchFeed(Uint8Array.of(23,2,0,0,style,1,65,1,9,1,66),()=>{});
  const f=join(28*8+5);
  expect(f.jelly).toBe(true);
  expect(f.fighters[0]).toEqual({name:'A',color:5,slot:0,outfit:28});
  expect(()=>join(29*8)).toThrow('Invalid fighter identity');
});
