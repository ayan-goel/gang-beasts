const STEP_SECONDS = 1 / 60;
const MAX_CATCH_UP_STEPS = 4;

export class FixedClock {
  private accumulator = 0;
  droppedSeconds = 0;

  clearDebt(): void {
    this.accumulator = 0;
  }

  advance(seconds: number, waitingTicks = 0, solveMs = Infinity): number {
    if (!Number.isFinite(seconds) || seconds < 0) return 0;
    this.accumulator += seconds;
    const available = Math.floor((this.accumulator + 1e-10) / STEP_SECONDS);
    // A slow draw need not slow the match clock when its physics solves are cheap.
    // Allow extra steps only while their estimated total fits 6 ms, capped at 200 ms of game time.
    const activeBudget = Math.max(MAX_CATCH_UP_STEPS, Math.min(12, Math.floor(6 / solveMs)));
    const budget = waitingTicks ? Math.max(waitingTicks, MAX_CATCH_UP_STEPS) : activeBudget;
    const steps = Math.min(available, budget);
    this.droppedSeconds += (available - steps) * STEP_SECONDS;
    this.accumulator = Math.max(0, this.accumulator - available * STEP_SECONDS);
    return steps;
  }
}
