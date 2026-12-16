import {AdaptiveQuality} from '../AdaptiveQuality';

export class FrameBudget {
  private readonly adaptive = new AdaptiveQuality();
  private stalls=0;
  get step() {return this.adaptive.step;}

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
