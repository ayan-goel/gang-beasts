// Short dips include shader warm-up. Restoring detail needs longer evidence of headroom.
export class AdaptiveQuality {
  step = 0;
  private slow = 0;
  private fast = 0;

  reset() {
    this.step = this.slow = this.fast = 0;
  }

  observe(seconds: number, visible: boolean) {
    if (!visible || seconds <= 0 || seconds > 1) {
      this.slow = this.fast = 0;
      return false;
    }
    const elapsed = Math.min(seconds, .1);
    this.slow = seconds > 1/35 ? this.slow + elapsed : 0;
    this.fast = seconds < 1/52 ? this.fast + elapsed : 0;
    if (this.slow >= .8 && this.step < 2) this.step++;
    else if (this.fast >= 8 && this.step > 0) this.step--;
    else return false;
    this.slow = this.fast = 0;
    return true;
  }
}
