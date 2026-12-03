let ctx: AudioContext | null = null;
function getCtx(): AudioContext | null {
  try {
    const AudioCtx = window.AudioContext || (window as any).webkitAudioContext;
    if (!AudioCtx) return null;
    if (!ctx) ctx = new AudioCtx();
    return ctx;
  } catch {
    return null;
  }
}

function tone(freq: number, start: number, dur: number, type: OscillatorType = "triangle", gain = 0.08) {
  const c = getCtx();
  if (!c) return;
  const osc = c.createOscillator();
  const g = c.createGain();
  osc.type = type;
  osc.frequency.setValueAtTime(freq, c.currentTime + start);
  g.gain.setValueAtTime(gain, c.currentTime + start);
  g.gain.exponentialRampToValueAtTime(0.0001, c.currentTime + start + dur);
  osc.connect(g);
  g.connect(c.destination);
  osc.start(c.currentTime + start);
  osc.stop(c.currentTime + start + dur);
}

export const sfx = {
  up: () => {
    tone(440, 0, 0.12);
    tone(587.33, 0.09, 0.16);
  },
  cash: () => {
    tone(523.25, 0, 0.1);
    tone(659.25, 0.08, 0.1);
    tone(783.99, 0.16, 0.2);
  },
  summit: () => {
    tone(523.25, 0, 0.12);
    tone(659.25, 0.1, 0.12);
    tone(783.99, 0.2, 0.14);
    tone(1046.5, 0.32, 0.35);
  },
  fall: () => {
    tone(280, 0, 0.14, "sawtooth", 0.06);
    tone(190, 0.12, 0.24, "sawtooth", 0.06);
  },
};
