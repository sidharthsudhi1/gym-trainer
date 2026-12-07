// Keeps the screen on during a workout and beeps when a rest ends. iPhones
// have no vibration API, and a locked phone stops the page, so the screen
// stays awake (Screen Wake Lock) and the beep uses Web Audio, which iOS only
// allows after a tap: `unlock` runs on Start and on each ticked set.
(() => {
  let ctx = null;
  let lock = null;
  let wanted = false;

  async function request() {
    if (!wanted || lock || !('wakeLock' in navigator) || document.visibilityState !== 'visible') return;
    try {
      lock = await navigator.wakeLock.request('screen');
      lock.addEventListener('release', () => {
        lock = null;
      });
    } catch {
      // Low battery mode or an older browser: the workout still works.
    }
  }

  // The lock is dropped whenever the app is hidden; take it again on return.
  document.addEventListener('visibilitychange', request);

  window.gtAlerts = {
    unlock() {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!Ctx) return;
      if (!ctx) ctx = new Ctx();
      if (ctx.state === 'suspended') ctx.resume();
    },

    /** Three short beeps. Silent until `unlock` has run once. */
    beep() {
      if (!ctx || ctx.state !== 'running') return;
      const t0 = ctx.currentTime;
      for (let i = 0; i < 3; i++) {
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.frequency.value = 880;
        const t = t0 + i * 0.25;
        gain.gain.setValueAtTime(0.0001, t);
        gain.gain.exponentialRampToValueAtTime(0.4, t + 0.01);
        gain.gain.exponentialRampToValueAtTime(0.0001, t + 0.15);
        osc.connect(gain).connect(ctx.destination);
        osc.start(t);
        osc.stop(t + 0.16);
      }
    },

    keepAwake(on) {
      wanted = on;
      if (on) request();
      else if (lock) {
        lock.release();
        lock = null;
      }
    },
  };
})();
