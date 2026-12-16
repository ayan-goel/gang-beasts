import {AdaptiveQuality} from '../AdaptiveQuality';

export class FrameBudget {
  private readonly adaptive = new AdaptiveQuality();
  private stalls=0;
  get step() {return this.adaptive.step;}

  settings(quality:string) {
    if(quality==='auto') return {scale:[1,.74,.43][this.step]!,film:this.step<2};
    return {scale:quality==='low'?.52:quality==='medium'?.8:1,film:quality!=='low'};
  }

  pixelRatio(quality:string,ratio:number,pixels:number,software:boolean) {
    // Bound the multisampled colour and depth targets before the first timing
    // sample. A 4K display otherwise stalls even the character picker on slow GPUs.
    const limit=software?1100000:quality==='auto'?1600000:Infinity;
    return this.settings(quality).scale*Math.min(software?1:1.65,ratio,Math.sqrt(limit/pixels));
  }

  observe(seconds:number) {
    // A single stall is common on shader compilation. Three consecutive
    // frames below 6 fps need immediate relief even on a reported GPU.
    this.stalls=seconds>1/6?this.stalls+1:0;
    if (this.stalls>=3 && this.adaptive.step<2) {
      this.adaptive.step=2;
      return true;
    }
    return this.adaptive.observe(seconds,!globalThis.document?.hidden);
  }
}
