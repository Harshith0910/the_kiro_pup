/**
 * Original procedural cartoon sounds for Kiro using the Web Audio API.
 * Zero audio files, zero copyrighted clips, 100% offline.
 */
window.KiroAudio = (() => {
  let ctx = null;
  let muted = false;

  function ensureContext() {
    if (muted) return null;
    try {
      if (!ctx) {
        const AudioCtx = window.AudioContext || window.webkitAudioContext;
        if (!AudioCtx) return null;
        ctx = new AudioCtx();
      }
      if (ctx.state === "suspended") {
        ctx.resume().catch(() => {});
      }
      return ctx;
    } catch {
      return null;
    }
  }

  function unlock() {
    ensureContext();
  }

  function setMuted(value) {
    muted = Boolean(value);
  }

  function playNoiseBurst(audio, startTime, duration, filterFreq, gainPeak) {
    const sampleCount = Math.floor(audio.sampleRate * duration);
    const buffer = audio.createBuffer(1, sampleCount, audio.sampleRate);
    const data = buffer.getChannelData(0);
    for (let i = 0; i < sampleCount; i++) {
      data[i] = Math.random() * 2 - 1;
    }
    const src = audio.createBufferSource();
    src.buffer = buffer;

    const filter = audio.createBiquadFilter();
    filter.type = "bandpass";
    filter.frequency.setValueAtTime(filterFreq, startTime);
    filter.Q.setValueAtTime(2.2, startTime);

    const gain = audio.createGain();
    gain.gain.setValueAtTime(0.001, startTime);
    gain.gain.linearRampToValueAtTime(gainPeak, startTime + 0.012);
    gain.gain.exponentialRampToValueAtTime(0.001, startTime + duration);

    src.connect(filter);
    filter.connect(gain);
    gain.connect(audio.destination);
    src.start(startTime);
  }

  function singleBark(audio, t, pitchScale = 1) {
    const osc = audio.createOscillator();
    const filter = audio.createBiquadFilter();
    const gain = audio.createGain();

    osc.type = "sawtooth";
    osc.frequency.setValueAtTime(340 * pitchScale, t);
    osc.frequency.exponentialRampToValueAtTime(640 * pitchScale, t + 0.032);
    osc.frequency.exponentialRampToValueAtTime(260 * pitchScale, t + 0.13);

    filter.type = "lowpass";
    filter.frequency.setValueAtTime(1900, t);
    filter.frequency.exponentialRampToValueAtTime(620, t + 0.14);

    gain.gain.setValueAtTime(0.001, t);
    gain.gain.linearRampToValueAtTime(0.16, t + 0.018);
    gain.gain.exponentialRampToValueAtTime(0.001, t + 0.14);

    osc.connect(filter);
    filter.connect(gain);
    gain.connect(audio.destination);
    osc.start(t);
    osc.stop(t + 0.15);

    playNoiseBurst(audio, t, 0.075, 1100, 0.07);
  }

  function playBark(double = false) {
    const audio = ensureContext();
    if (!audio) return;
    const t = audio.currentTime;
    singleBark(audio, t, 1.0);
    if (double) {
      singleBark(audio, t + 0.21, 1.12);
    }
  }

  function playSqueak() {
    const audio = ensureContext();
    if (!audio) return;
    const t = audio.currentTime;
    const osc = audio.createOscillator();
    const gain = audio.createGain();

    osc.type = "sine";
    osc.frequency.setValueAtTime(1020, t);
    osc.frequency.exponentialRampToValueAtTime(1640, t + 0.055);
    osc.frequency.exponentialRampToValueAtTime(1280, t + 0.12);

    gain.gain.setValueAtTime(0.001, t);
    gain.gain.linearRampToValueAtTime(0.11, t + 0.018);
    gain.gain.exponentialRampToValueAtTime(0.001, t + 0.13);

    osc.connect(gain);
    gain.connect(audio.destination);
    osc.start(t);
    osc.stop(t + 0.14);
  }

  function playBounce() {
    const audio = ensureContext();
    if (!audio) return;
    const t = audio.currentTime;
    const osc = audio.createOscillator();
    const gain = audio.createGain();

    osc.type = "triangle";
    osc.frequency.setValueAtTime(220, t);
    osc.frequency.exponentialRampToValueAtTime(520, t + 0.09);
    osc.frequency.exponentialRampToValueAtTime(340, t + 0.18);

    gain.gain.setValueAtTime(0.001, t);
    gain.gain.linearRampToValueAtTime(0.13, t + 0.015);
    gain.gain.exponentialRampToValueAtTime(0.001, t + 0.2);

    osc.connect(gain);
    gain.connect(audio.destination);
    osc.start(t);
    osc.stop(t + 0.21);
  }

  function playWhine() {
    const audio = ensureContext();
    if (!audio) return;
    const t = audio.currentTime;
    const osc = audio.createOscillator();
    const lfo = audio.createOscillator();
    const lfoGain = audio.createGain();
    const filter = audio.createBiquadFilter();
    const gain = audio.createGain();

    osc.type = "triangle";
    osc.frequency.setValueAtTime(760, t);
    osc.frequency.exponentialRampToValueAtTime(540, t + 0.24);
    osc.frequency.exponentialRampToValueAtTime(390, t + 0.48);

    lfo.frequency.setValueAtTime(11, t);
    lfoGain.gain.setValueAtTime(18, t);
    lfo.connect(lfoGain);
    lfoGain.connect(osc.frequency);

    filter.type = "lowpass";
    filter.frequency.setValueAtTime(1300, t);

    gain.gain.setValueAtTime(0.001, t);
    gain.gain.linearRampToValueAtTime(0.11, t + 0.06);
    gain.gain.exponentialRampToValueAtTime(0.001, t + 0.5);

    osc.connect(filter);
    filter.connect(gain);
    gain.connect(audio.destination);

    lfo.start(t);
    osc.start(t);
    lfo.stop(t + 0.52);
    osc.stop(t + 0.52);
  }

  function playPlayDead() {
    const audio = ensureContext();
    if (!audio) return;
    const t = audio.currentTime;

    // Dramatic slide-down sigh
    const slide = audio.createOscillator();
    const slideGain = audio.createGain();
    slide.type = "sine";
    slide.frequency.setValueAtTime(620, t);
    slide.frequency.exponentialRampToValueAtTime(170, t + 0.42);
    slideGain.gain.setValueAtTime(0.001, t);
    slideGain.gain.linearRampToValueAtTime(0.1, t + 0.03);
    slideGain.gain.exponentialRampToValueAtTime(0.001, t + 0.44);
    slide.connect(slideGain);
    slideGain.connect(audio.destination);
    slide.start(t);
    slide.stop(t + 0.45);

    // Soft cartoon thud
    const thud = audio.createOscillator();
    const thudGain = audio.createGain();
    thud.type = "sine";
    thud.frequency.setValueAtTime(115, t + 0.34);
    thud.frequency.exponentialRampToValueAtTime(46, t + 0.5);
    thudGain.gain.setValueAtTime(0.001, t + 0.34);
    thudGain.gain.linearRampToValueAtTime(0.18, t + 0.355);
    thudGain.gain.exponentialRampToValueAtTime(0.001, t + 0.52);
    thud.connect(thudGain);
    thudGain.connect(audio.destination);
    thud.start(t + 0.34);
    thud.stop(t + 0.54);
  }

  function playDrink() {
    const audio = ensureContext();
    if (!audio) return;
    const base = audio.currentTime;
    const pitches = [
      [250, 490],
      [295, 530],
      [340, 610],
    ];
    pitches.forEach(([f0, f1], idx) => {
      const t = base + idx * 0.24;
      const osc = audio.createOscillator();
      const gain = audio.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(f0, t);
      osc.frequency.exponentialRampToValueAtTime(f1, t + 0.14);
      gain.gain.setValueAtTime(0.001, t);
      gain.gain.linearRampToValueAtTime(0.13, t + 0.03);
      gain.gain.exponentialRampToValueAtTime(0.001, t + 0.17);
      osc.connect(gain);
      gain.connect(audio.destination);
      osc.start(t);
      osc.stop(t + 0.18);
    });
  }

  function playZoomies() {
    const audio = ensureContext();
    if (!audio) return;
    const base = audio.currentTime;
    singleBark(audio, base, 1.24);
    const notes = [523.25, 659.25, 783.99, 1046.5];
    notes.forEach((freq, i) => {
      const t = base + 0.16 + i * 0.075;
      const osc = audio.createOscillator();
      const gain = audio.createGain();
      osc.type = "triangle";
      osc.frequency.setValueAtTime(freq, t);
      gain.gain.setValueAtTime(0.001, t);
      gain.gain.linearRampToValueAtTime(0.09, t + 0.015);
      gain.gain.exponentialRampToValueAtTime(0.001, t + 0.18);
      osc.connect(gain);
      gain.connect(audio.destination);
      osc.start(t);
      osc.stop(t + 0.19);
    });
  }

  function playSnooze() {
    const audio = ensureContext();
    if (!audio) return;
    const base = audio.currentTime;
    [659.25, 523.25].forEach((freq, i) => {
      const t = base + i * 0.12;
      const osc = audio.createOscillator();
      const gain = audio.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(freq, t);
      gain.gain.setValueAtTime(0.001, t);
      gain.gain.linearRampToValueAtTime(0.08, t + 0.02);
      gain.gain.exponentialRampToValueAtTime(0.001, t + 0.22);
      osc.connect(gain);
      gain.connect(audio.destination);
      osc.start(t);
      osc.stop(t + 0.24);
    });
  }

  return {
    unlock,
    setMuted,
    playBark,
    playSqueak,
    playBounce,
    playWhine,
    playPlayDead,
    playDrink,
    playZoomies,
    playSnooze,
  };
})();
