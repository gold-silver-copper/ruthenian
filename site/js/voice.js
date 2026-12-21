// Procedural Klatt-style Web Audio formant synthesizer for Ruthenian §2 phonology.
// Zero dependencies: pure Web Audio API + deterministic Ruthenian grapheme-to-phone parser.

const MAX_WORDS = 16;
const BASE_F0 = 128;

const VOWELS = new Set(['a', 'e', 'i', 'o', 'u', 'y']);
const PALATALIZABLE = new Set([
  'p', 'b', 't', 'd', 'k', 'g', 'f', 'v', 's', 'z', 'm', 'n', 'l', 'r',
]);
const MULTI_CONS = ['szcz', 'tcz', 'dzz', 'cz', 'sz', 'zz'];

const VOWEL_FORMANTS = {
  a: [730, 1180, 2500],
  e: [500, 1850, 2550],
  i: [290, 2320, 3000],
  o: [470, 860, 2400],
  u: [310, 720, 2350],
  y: [340, 1520, 2450],
};

const FORMANT_Q = [6, 9, 11];
const FORMANT_GAIN = [1.0, 0.55, 0.25];
const PALATAL_F2 = 2250;

// Manner codes: 0=vowel, 1=stop, 2=fricative, 3=affricate, 4=nasal, 5=lateral, 6=trill, 7=glide, 8=szcz
const CONS_SPEC = {
  p:    { m: 1, v: false, dur: 0.044, burst: 0.020, freq: 700,  sFreq: 1150, q: 1.5, nGain: 0.36, locus: 850 },
  b:    { m: 1, v: true,  dur: 0.042, burst: 0.016, freq: 700,  sFreq: 1100, q: 1.5, nGain: 0.24, locus: 850 },
  t:    { m: 1, v: false, dur: 0.044, burst: 0.020, freq: 3400, sFreq: 3900, q: 2.2, nGain: 0.38, locus: 1700 },
  d:    { m: 1, v: true,  dur: 0.042, burst: 0.016, freq: 3400, sFreq: 3800, q: 2.2, nGain: 0.24, locus: 1700 },
  k:    { m: 1, v: false, dur: 0.046, burst: 0.022, freq: 1800, sFreq: 2450, q: 2.4, nGain: 0.38, locus: 1550 },
  g:    { m: 1, v: true,  dur: 0.042, burst: 0.018, freq: 1800, sFreq: 2400, q: 2.4, nGain: 0.24, locus: 1550 },
  f:    { m: 2, v: false, dur: 0.070, burst: 0,     freq: 3200, sFreq: 3500, q: 1.6, nGain: 0.17, locus: 950 },
  v:    { m: 2, v: true,  dur: 0.064, burst: 0,     freq: 3200, sFreq: 3500, q: 1.6, nGain: 0.12, locus: 950 },
  s:    { m: 2, v: false, dur: 0.082, burst: 0,     freq: 5400, sFreq: 5600, q: 3.0, nGain: 0.26, locus: 1700 },
  z:    { m: 2, v: true,  dur: 0.076, burst: 0,     freq: 5400, sFreq: 5600, q: 3.0, nGain: 0.20, locus: 1700 },
  sz:   { m: 2, v: false, dur: 0.086, burst: 0,     freq: 2500, sFreq: 2800, q: 2.5, nGain: 0.28, locus: 1750 },
  zz:   { m: 2, v: true,  dur: 0.080, burst: 0,     freq: 2500, sFreq: 2800, q: 2.5, nGain: 0.22, locus: 1750 },
  h:    { m: 2, v: false, dur: 0.078, burst: 0,     freq: 1550, sFreq: 2100, q: 2.1, nGain: 0.25, locus: 1450 },
  c:    { m: 3, v: false, dur: 0.038, burst: 0.048, freq: 5300, sFreq: 5500, q: 3.0, nGain: 0.28, locus: 1700 },
  cz:   { m: 3, v: false, dur: 0.038, burst: 0.050, freq: 2700, sFreq: 3050, q: 2.5, nGain: 0.28, locus: 1850 },
  tcz:  { m: 3, v: false, dur: 0.054, burst: 0.052, freq: 2700, sFreq: 3000, q: 2.5, nGain: 0.29, locus: 1850 },
  dzz:  { m: 3, v: true,  dur: 0.040, burst: 0.050, freq: 2500, sFreq: 2800, q: 2.4, nGain: 0.23, locus: 1800 },
  szcz: { m: 8, v: false, dur: 0.056, burst: 0.052, freq: 2500, sFreq: 2900, q: 2.5, nGain: 0.28, locus: 1850 },
  m:    { m: 4, v: true,  dur: 0.068, burst: 0,     f: [270, 1100, 2300], sf: [270, 2050, 2500], locus: 900 },
  n:    { m: 4, v: true,  dur: 0.066, burst: 0,     f: [270, 1550, 2400], sf: [270, 2150, 2600], locus: 1700 },
  l:    { m: 5, v: true,  dur: 0.068, burst: 0,     f: [360, 1050, 2500], sf: [330, 1950, 2650], locus: 1050 },
  r:    { m: 6, v: true,  dur: 0.084, burst: 0,     f: [420, 1350, 2200], sf: [360, 1950, 2450], locus: 1550 },
  j:    { m: 7, v: true,  dur: 0.054, burst: 0,     f: [290, 2350, 3000], sf: [290, 2350, 3000], locus: 2350 },
};

function isAsciiLetter(code) {
  return (code >= 65 && code <= 90) || (code >= 97 && code <= 122);
}

function splitWords(text) {
  const words = [];
  let buf = '';
  let pendingPause = 0;

  const flush = () => {
    if (!buf) return;
    let clean = buf.toLowerCase();
    let start = 0;
    let end = clean.length;
    while (start < end && clean[start] === "'") start++;
    while (end > start && clean[end - 1] === "'") end--;
    clean = clean.slice(start, end);
    buf = '';
    if (clean && words.length < MAX_WORDS) {
      words.push({ text: clean, pauseAfter: 0 });
    }
  };

  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    const code = text.charCodeAt(i);
    if (isAsciiLetter(code) || ch === "'") {
      if (pendingPause > 0 && words.length > 0) {
        words[words.length - 1].pauseAfter = Math.max(
          words[words.length - 1].pauseAfter,
          pendingPause,
        );
      }
      pendingPause = 0;
      buf += ch;
    } else {
      flush();
      if (ch === '.' || ch === '!' || ch === '?' || ch === '\u2014') {
        pendingPause = Math.max(pendingPause, 0.22);
      } else if (ch === ',' || ch === ';' || ch === ':') {
        pendingPause = Math.max(pendingPause, 0.14);
      } else {
        pendingPause = Math.max(pendingPause, 0.065);
      }
    }
  }
  flush();
  return words;
}

function parseWord(word, wordIndex) {
  const phones = [];
  let afterSep = false;
  let i = 0;

  const prev = () => (!afterSep && phones.length > 0 ? phones[phones.length - 1] : null);

  while (i < word.length) {
    const ch = word[i];

    if (ch === "'") {
      afterSep = true;
      i += 1;
      continue;
    }

    let matched = null;
    for (let k = 0; k < MULTI_CONS.length; k++) {
      const tok = MULTI_CONS[k];
      if (word.startsWith(tok, i)) {
        matched = tok;
        break;
      }
    }
    if (matched) {
      phones.push({
        phone: matched,
        vowel: false,
        soft: false,
        stress: false,
        palatal: false,
        word: wordIndex,
        pause: 0,
      });
      afterSep = false;
      i += matched.length;
      continue;
    }

    if (ch === 'j') {
      const next = i + 1 < word.length ? word[i + 1] : '';
      const p = prev();
      if (next && VOWELS.has(next)) {
        if (p && !p.vowel && PALATALIZABLE.has(p.phone)) {
          p.soft = true;
          phones.push({
            phone: next,
            vowel: true,
            soft: false,
            stress: false,
            palatal: true,
            word: wordIndex,
            pause: 0,
          });
        } else {
          phones.push({
            phone: 'j',
            vowel: false,
            soft: true,
            stress: false,
            palatal: false,
            word: wordIndex,
            pause: 0,
          });
          phones.push({
            phone: next,
            vowel: true,
            soft: false,
            stress: false,
            palatal: false,
            word: wordIndex,
            pause: 0,
          });
        }
        afterSep = false;
        i += 2;
        continue;
      }

      if (p && !p.vowel && p.phone !== 'j') {
        p.soft = true;
      } else {
        phones.push({
          phone: 'j',
          vowel: false,
          soft: true,
          stress: false,
          palatal: false,
          word: wordIndex,
          pause: 0,
        });
      }
      afterSep = false;
      i += 1;
      continue;
    }

    if (VOWELS.has(ch)) {
      const p = prev();
      let palatal = false;
      if (ch === 'i' && p && !p.vowel && PALATALIZABLE.has(p.phone)) {
        p.soft = true;
        palatal = true;
      }
      phones.push({
        phone: ch,
        vowel: true,
        soft: false,
        stress: false,
        palatal,
        word: wordIndex,
        pause: 0,
      });
      afterSep = false;
      i += 1;
      continue;
    }

    if (ch === 'x') {
      phones.push(
        { phone: 'k', vowel: false, soft: false, stress: false, palatal: false, word: wordIndex, pause: 0 },
        { phone: 's', vowel: false, soft: false, stress: false, palatal: false, word: wordIndex, pause: 0 },
      );
    } else {
      const mapped = ch === 'w' ? 'v' : ch === 'q' ? 'k' : ch;
      if (CONS_SPEC[mapped]) {
        phones.push({
          phone: mapped,
          vowel: false,
          soft: false,
          stress: false,
          palatal: false,
          word: wordIndex,
          pause: 0,
        });
      }
    }
    afterSep = false;
    i += 1;
  }

  // East Slavic default stress: penultimate syllable (or sole syllable for monosyllables).
  const vowelIdx = [];
  for (let idx = 0; idx < phones.length; idx++) {
    if (phones[idx].vowel) vowelIdx.push(idx);
  }
  if (vowelIdx.length === 1) {
    phones[vowelIdx[0]].stress = true;
  } else if (vowelIdx.length >= 2) {
    phones[vowelIdx[vowelIdx.length - 2]].stress = true;
  }

  return phones;
}

export function parsePhones(text) {
  if (typeof text !== 'string') return [];
  const words = splitWords(text);
  const out = [];
  for (let w = 0; w < words.length; w++) {
    const segs = parseWord(words[w].text, w);
    for (let j = 0; j < segs.length; j++) out.push(segs[j]);
    if (w < words.length - 1 && words[w].pauseAfter > 0) {
      out.push({
        phone: '_',
        vowel: false,
        soft: false,
        stress: false,
        palatal: false,
        word: w,
        pause: words[w].pauseAfter,
      });
    }
  }
  return out;
}

// ---------------------------------------------------------------------------
// Procedural Klatt-style Web Audio Synthesizer
// ---------------------------------------------------------------------------

let audioCtx = null;
let masterBus = null;
let noiseBuffer = null;
let activeUtterance = null;
let activeGen = 0;

function ensureAudio() {
  if (audioCtx) return audioCtx;
  const Ctx = globalThis.AudioContext || globalThis.webkitAudioContext;
  if (!Ctx) return null;

  audioCtx = new Ctx();

  const compressor = audioCtx.createDynamicsCompressor();
  compressor.threshold.value = -12;
  compressor.knee.value = 18;
  compressor.ratio.value = 4;
  compressor.attack.value = 0.003;
  compressor.release.value = 0.08;

  const masterGain = audioCtx.createGain();
  masterGain.gain.value = 0.85;

  compressor.connect(masterGain).connect(audioCtx.destination);
  masterBus = compressor;

  // Deterministic 1.5s white-noise buffer reused across all utterances.
  const len = Math.max(1, Math.floor(audioCtx.sampleRate * 1.5));
  noiseBuffer = audioCtx.createBuffer(1, len, audioCtx.sampleRate);
  const data = noiseBuffer.getChannelData(0);
  let seed = 0x9e3779b9;
  for (let i = 0; i < len; i++) {
    seed ^= seed << 13;
    seed ^= seed >>> 17;
    seed ^= seed << 5;
    data[i] = ((seed >>> 0) / 0x80000000) - 1;
  }

  return audioCtx;
}

function clampHz(hz, nyquist) {
  return Math.max(50, Math.min(hz, nyquist * 0.9));
}

function phoneDuration(p, idx, phones) {
  if (p.phone === '_') return p.pause;
  if (p.vowel) {
    let dur = p.stress ? 0.114 : 0.090;
    const isFinal = idx === phones.length - 1 || phones[idx + 1].phone === '_';
    if (isFinal) dur *= 1.12;
    return dur;
  }
  const spec = CONS_SPEC[p.phone];
  if (!spec) return 0.04;
  const isInit = idx === 0 || phones[idx - 1].phone === '_';
  const isBeforeBoundary = idx === phones.length - 1 || phones[idx + 1].phone === '_';
  const softTail = (p.soft && isBeforeBoundary && (spec.m === 1 || spec.m === 2 || spec.m === 3)) ? 0.020 : 0;

  if (spec.m === 1) {
    const closure = isInit ? 0.018 : spec.dur;
    return closure + spec.burst + softTail;
  }
  if (spec.m === 3) {
    const closure = isInit ? Math.min(0.024, spec.dur) : spec.dur;
    return closure + spec.burst + softTail;
  }
  if (spec.m === 8) {
    return spec.dur + 0.022 + spec.burst + softTail;
  }
  return spec.dur + softTail;
}

function setBtnPressed(btn, pressed) {
  btn?.setAttribute?.('aria-pressed', pressed ? 'true' : 'false');
}

function cancelActive(fadeSec) {
  const cur = activeUtterance;
  activeUtterance = null;
  if (!cur) return;

  if (cur.timer !== null) clearTimeout(cur.timer);
  setBtnPressed(cur.btn, false);

  const { ctx, uttGain, sources } = cur;
  if (!ctx || !uttGain) return;

  const now = ctx.currentTime;
  const g = uttGain.gain;
  if (g.cancelAndHoldAtTime) {
    g.cancelAndHoldAtTime(now);
  } else {
    g.cancelScheduledValues(now);
    g.setValueAtTime(Math.max(0.0001, g.value), now);
  }
  g.linearRampToValueAtTime(0, now + fadeSec);

  const stopAt = now + fadeSec + 0.008;
  for (let i = 0; i < sources.length; i++) {
    try {
      sources[i].stop(stopAt);
    } catch (_) {
      // Already stopped.
    }
  }
  setTimeout(() => {
    try {
      uttGain.disconnect();
    } catch (_) {
      // Already disconnected.
    }
  }, Math.ceil((fadeSec + 0.03) * 1000));
}

function scheduleUtterance(ctx, phones, isQuestion, gen, btn) {
  if (gen !== activeGen) return;

  const nyquist = ctx.sampleRate * 0.5;
  const startTime = ctx.currentTime + 0.015;

  const durations = new Array(phones.length);
  let totalDur = 0;
  for (let i = 0; i < phones.length; i++) {
    durations[i] = phoneDuration(phones[i], i, phones);
    totalDur += durations[i];
  }
  if (totalDur <= 0) {
    setBtnPressed(btn, false);
    return;
  }

  // Utterance master gain (clean fade-in / fade-out and 20ms cancel ramp).
  const uttGain = ctx.createGain();
  uttGain.gain.setValueAtTime(0, startTime);
  uttGain.gain.linearRampToValueAtTime(1.0, startTime + 0.006);
  uttGain.gain.setValueAtTime(1.0, startTime + totalDur + 0.015);
  uttGain.gain.linearRampToValueAtTime(0, startTime + totalDur + 0.035);
  uttGain.connect(masterBus);

  // Voiced warmth lowpass (above F3 max 3000 Hz, softens upper sawtooth aliasing).
  const voiceWarmth = ctx.createBiquadFilter();
  voiceWarmth.type = 'lowpass';
  voiceWarmth.frequency.value = clampHz(4400, nyquist);
  voiceWarmth.Q.value = 0.7;
  voiceWarmth.connect(uttGain);

  // Glottal source: baritone sawtooth + gentle natural vibrato.
  const glottal = ctx.createOscillator();
  glottal.type = 'sawtooth';
  glottal.frequency.setValueAtTime(BASE_F0 * 1.05, startTime);

  const vibrato = ctx.createOscillator();
  vibrato.type = 'sine';
  vibrato.frequency.value = 5.2;
  const vibDepth = ctx.createGain();
  vibDepth.gain.value = 1.35;
  vibrato.connect(vibDepth).connect(glottal.frequency);

  const voiceGain = ctx.createGain();
  voiceGain.gain.setValueAtTime(0, startTime);
  glottal.connect(voiceGain);

  // Three parallel Klatt formant bandpass resonators.
  const formants = [];
  const fGains = [];
  const initF = VOWEL_FORMANTS.a;
  for (let k = 0; k < 3; k++) {
    const bp = ctx.createBiquadFilter();
    bp.type = 'bandpass';
    bp.frequency.setValueAtTime(clampHz(initF[k], nyquist), startTime);
    bp.Q.value = FORMANT_Q[k];

    const fg = ctx.createGain();
    fg.gain.setValueAtTime(FORMANT_GAIN[k], startTime);

    voiceGain.connect(bp).connect(fg).connect(voiceWarmth);
    formants.push(bp);
    fGains.push(fg);
  }

  // Noise branch: shared looping white-noise buffer -> bandpass -> gain -> ceiling lowpass.
  const noiseSrc = ctx.createBufferSource();
  noiseSrc.buffer = noiseBuffer;
  noiseSrc.loop = true;

  const noiseFilter = ctx.createBiquadFilter();
  noiseFilter.type = 'bandpass';
  noiseFilter.frequency.setValueAtTime(clampHz(2500, nyquist), startTime);
  noiseFilter.Q.setValueAtTime(2.5, startTime);

  const noiseGain = ctx.createGain();
  noiseGain.gain.setValueAtTime(0, startTime);

  const noiseCeiling = ctx.createBiquadFilter();
  noiseCeiling.type = 'lowpass';
  noiseCeiling.frequency.value = clampHz(7200, nyquist);
  noiseCeiling.Q.value = 0.7;

  noiseSrc.connect(noiseFilter).connect(noiseGain).connect(noiseCeiling).connect(uttGain);

  const rampFormants = (f, t, gMul) => {
    for (let k = 0; k < 3; k++) {
      formants[k].frequency.exponentialRampToValueAtTime(clampHz(f[k], nyquist), t);
      fGains[k].gain.linearRampToValueAtTime(FORMANT_GAIN[k] * gMul[k], t);
    }
  };

  const setFormants = (f, t, gMul) => {
    for (let k = 0; k < 3; k++) {
      formants[k].frequency.setValueAtTime(clampHz(f[k], nyquist), t);
      fGains[k].gain.setValueAtTime(FORMANT_GAIN[k] * gMul[k], t);
    }
  };

  const baselineF0 = (t) => {
    const u = Math.max(0, Math.min(1, (t - startTime) / totalDur));
    return BASE_F0 * (1.06 - 0.21 * u);
  };

  const lastVowelIndex = (() => {
    for (let i = phones.length - 1; i >= 0; i--) {
      if (phones[i].vowel) return i;
    }
    return -1;
  })();

  let cursor = startTime;

  for (let i = 0; i < phones.length; i++) {
    const p = phones[i];
    const dur = durations[i];
    const t0 = cursor;
    const t1 = cursor + dur;
    const prev = i > 0 ? phones[i - 1] : null;
    const next = i + 1 < phones.length ? phones[i + 1] : null;

    if (p.phone === '_') {
      voiceGain.gain.linearRampToValueAtTime(0, t0 + 0.008);
      noiseGain.gain.linearRampToValueAtTime(0, t0 + 0.006);
      voiceGain.gain.setValueAtTime(0, t1);
      noiseGain.gain.setValueAtTime(0, t1);
      cursor = t1;
      continue;
    }

    if (p.vowel) {
      const target = VOWEL_FORMANTS[p.phone] || VOWEL_FORMANTS.a;
      const trans = Math.min(0.032, dur * 0.34);

      if (p.palatal) {
        setFormants([Math.min(target[0], 340), PALATAL_F2, Math.max(target[2], 2850)], t0, [1, 1, 1]);
        rampFormants(target, t0 + trans, [1, 1, 1]);
      } else if (prev && !prev.vowel && prev.phone !== '_' && CONS_SPEC[prev.phone]) {
        const prevSpec = CONS_SPEC[prev.phone];
        const startF2 = prev.soft ? PALATAL_F2 : prevSpec.locus;
        setFormants([Math.min(target[0], 420), startF2, target[2]], t0, [1, 1, 1]);
        rampFormants(target, t0 + Math.min(0.024, dur * 0.28), [1, 1, 1]);
      } else {
        rampFormants(target, t0 + Math.min(0.022, dur * 0.25), [1, 1, 1]);
      }

      // Anticipatory high-F2 palatal offglide into a following soft consonant.
      if (next && !next.vowel && next.soft && next.phone !== '_') {
        const offStart = Math.max(t0 + trans, t1 - 0.024);
        rampFormants(target, offStart, [1, 1, 1]);
        rampFormants([Math.min(target[0], 340), 2150, Math.max(target[2], 2800)], t1, [1, 1, 1]);
      } else {
        rampFormants(target, t1 - 0.005, [1, 1, 1]);
      }

      // Smooth voicing envelope & stress-shaped F0 intonation contour.
      const peakAmp = p.stress ? 1.50 : 1.24;
      const baseMid = baselineF0(t0 + dur * 0.45);
      const baseEnd = baselineF0(t1);

      voiceGain.gain.linearRampToValueAtTime(peakAmp, t0 + 0.012);
      voiceGain.gain.linearRampToValueAtTime(peakAmp * 0.92, t1 - 0.010);
      noiseGain.gain.linearRampToValueAtTime(0, t0 + 0.006);

      if (p.stress) {
        const peakF0 = baseMid * 1.18;
        glottal.frequency.exponentialRampToValueAtTime(clampHz(peakF0, nyquist), t0 + dur * 0.45);
        const endF0 = (isQuestion && i === lastVowelIndex) ? peakF0 * 1.12 : baseEnd;
        glottal.frequency.exponentialRampToValueAtTime(clampHz(endF0, nyquist), t1);
      } else {
        const endF0 = (isQuestion && i === lastVowelIndex) ? baseMid * 1.16 : baseEnd * 0.97;
        glottal.frequency.exponentialRampToValueAtTime(clampHz(baseMid * 0.99, nyquist), t0 + dur * 0.5);
        glottal.frequency.exponentialRampToValueAtTime(clampHz(endF0, nyquist), t1);
      }

      cursor = t1;
      continue;
    }

    const spec = CONS_SPEC[p.phone];
    if (!spec) {
      cursor = t1;
      continue;
    }

    const isInit = i === 0 || (prev && prev.phone === '_');
    const isBeforeBoundary = i === phones.length - 1 || (next && next.phone === '_');
    const softTail = (p.soft && isBeforeBoundary && (spec.m === 1 || spec.m === 2 || spec.m === 3)) ? 0.020 : 0;
    const f0Now = baselineF0(t0 + dur * 0.5);

    if (spec.m === 1) {
      // Stop: closure + burst (+ optional palatal release).
      const closureDur = isInit ? 0.018 : spec.dur;
      const burstStart = t0 + closureDur;
      const burstEnd = burstStart + spec.burst;

      if (spec.v) {
        setFormants([210, 900, 2200], t0, [0.45, 0.08, 0.04]);
        voiceGain.gain.linearRampToValueAtTime(0.55, t0 + 0.008);
        voiceGain.gain.setValueAtTime(0.52, burstStart);
        glottal.frequency.exponentialRampToValueAtTime(clampHz(f0Now * 0.92, nyquist), burstStart);
      } else {
        voiceGain.gain.linearRampToValueAtTime(0, t0 + 0.006);
        voiceGain.gain.setValueAtTime(0, burstEnd - 0.004);
      }

      noiseGain.gain.linearRampToValueAtTime(0, t0 + 0.005);
      noiseGain.gain.setValueAtTime(0, burstStart);
      noiseFilter.frequency.setValueAtTime(clampHz(p.soft ? spec.sFreq : spec.freq, nyquist), burstStart);
      noiseFilter.Q.setValueAtTime(spec.q, burstStart);
      noiseGain.gain.linearRampToValueAtTime(spec.nGain, burstStart + 0.004);
      noiseGain.gain.linearRampToValueAtTime(spec.nGain * 0.25, burstStart + spec.burst * 0.72);

      if (softTail > 0) {
        noiseGain.gain.linearRampToValueAtTime(0.11, burstEnd);
        noiseFilter.frequency.setValueAtTime(clampHz(3800, nyquist), burstEnd);
        noiseFilter.Q.setValueAtTime(2.6, burstEnd);
        noiseGain.gain.linearRampToValueAtTime(0, t1);
      } else {
        noiseGain.gain.linearRampToValueAtTime(0, burstEnd);
      }
    } else if (spec.m === 2) {
      // Fricative / hushing: bandpassed noise (+ voiced hum if voiced).
      const bodyEnd = t1 - softTail;
      noiseFilter.frequency.setValueAtTime(clampHz(p.soft ? spec.sFreq : spec.freq, nyquist), t0);
      noiseFilter.Q.setValueAtTime(spec.q, t0);
      noiseGain.gain.linearRampToValueAtTime(spec.nGain, t0 + 0.012);
      noiseGain.gain.setValueAtTime(spec.nGain, Math.max(t0 + 0.012, bodyEnd - 0.010));
      noiseGain.gain.linearRampToValueAtTime(softTail > 0 ? 0.10 : 0, bodyEnd);

      if (spec.v) {
        setFormants([240, p.soft ? PALATAL_F2 : spec.locus, 2400], t0, [0.55, 0.12, 0.06]);
        voiceGain.gain.linearRampToValueAtTime(0.75, t0 + 0.010);
        voiceGain.gain.setValueAtTime(0.70, bodyEnd - 0.008);
        glottal.frequency.exponentialRampToValueAtTime(clampHz(f0Now * 0.94, nyquist), bodyEnd);
      } else {
        voiceGain.gain.linearRampToValueAtTime(0, t0 + 0.008);
        voiceGain.gain.setValueAtTime(0, bodyEnd);
      }

      if (softTail > 0) {
        noiseFilter.frequency.setValueAtTime(clampHz(3700, nyquist), bodyEnd);
        noiseGain.gain.linearRampToValueAtTime(0, t1);
      }
    } else if (spec.m === 3) {
      // Affricate (c, cz, tcz, dzz): closure + sibilant/hushing release.
      const closureDur = isInit ? Math.min(0.024, spec.dur) : spec.dur;
      const relStart = t0 + closureDur;
      const relEnd = relStart + spec.burst;

      if (spec.v) {
        setFormants([220, spec.locus, 2350], t0, [0.50, 0.10, 0.05]);
        voiceGain.gain.linearRampToValueAtTime(0.65, t0 + 0.008);
        voiceGain.gain.setValueAtTime(0.65, relEnd - 0.006);
        glottal.frequency.exponentialRampToValueAtTime(clampHz(f0Now * 0.93, nyquist), relEnd);
      } else {
        voiceGain.gain.linearRampToValueAtTime(0, t0 + 0.006);
        voiceGain.gain.setValueAtTime(0, relEnd);
      }

      noiseGain.gain.linearRampToValueAtTime(0, t0 + 0.005);
      noiseGain.gain.setValueAtTime(0, relStart);
      noiseFilter.frequency.setValueAtTime(clampHz(p.soft ? spec.sFreq : spec.freq, nyquist), relStart);
      noiseFilter.Q.setValueAtTime(spec.q, relStart);
      noiseGain.gain.linearRampToValueAtTime(spec.nGain, relStart + 0.006);
      noiseGain.gain.setValueAtTime(spec.nGain * 0.85, Math.max(relStart + 0.008, relEnd - 0.010));
      noiseGain.gain.linearRampToValueAtTime(softTail > 0 ? 0.11 : 0, relEnd);

      if (softTail > 0) {
        noiseFilter.frequency.setValueAtTime(clampHz(3800, nyquist), relEnd);
        noiseGain.gain.linearRampToValueAtTime(0, t1);
      }
    } else if (spec.m === 8) {
      // szcz: sz frication + brief closure + cz release.
      const szEnd = t0 + spec.dur;
      const czStart = szEnd + 0.022;
      const czEnd = czStart + spec.burst;

      voiceGain.gain.linearRampToValueAtTime(0, t0 + 0.006);
      voiceGain.gain.setValueAtTime(0, t1);

      noiseFilter.frequency.setValueAtTime(clampHz(spec.freq, nyquist), t0);
      noiseFilter.Q.setValueAtTime(spec.q, t0);
      noiseGain.gain.linearRampToValueAtTime(spec.nGain, t0 + 0.010);
      noiseGain.gain.setValueAtTime(spec.nGain, szEnd - 0.008);
      noiseGain.gain.linearRampToValueAtTime(0, szEnd);

      noiseGain.gain.setValueAtTime(0, czStart);
      noiseFilter.frequency.setValueAtTime(clampHz(spec.sFreq, nyquist), czStart);
      noiseGain.gain.linearRampToValueAtTime(spec.nGain * 1.05, czStart + 0.006);
      noiseGain.gain.setValueAtTime(spec.nGain * 0.85, Math.max(czStart + 0.008, czEnd - 0.010));
      noiseGain.gain.linearRampToValueAtTime(0, t1);
    } else if (spec.m === 4) {
      // Nasal (m, n): warm low nasal murmur F1=270 Hz + anti-resonance damping in F2.
      const f = p.soft ? spec.sf : spec.f;
      const gMul = p.soft ? [0.85, 0.24, 0.16] : [0.85, 0.14, 0.14];
      rampFormants(f, t0 + 0.014, gMul);
      rampFormants(f, t1 - 0.006, gMul);
      voiceGain.gain.linearRampToValueAtTime(1.05, t0 + 0.010);
      voiceGain.gain.setValueAtTime(1.00, t1 - 0.008);
      noiseGain.gain.linearRampToValueAtTime(0, t0 + 0.006);
      glottal.frequency.exponentialRampToValueAtTime(clampHz(f0Now * 0.97, nyquist), t1);
    } else if (spec.m === 5) {
      // Lateral (l / lj): 360/1050 Hz hard, 330/1950 Hz soft.
      const f = p.soft ? spec.sf : spec.f;
      const gMul = p.soft ? [0.90, 0.72, 0.55] : [0.90, 0.58, 0.45];
      rampFormants(f, t0 + 0.014, gMul);
      rampFormants(f, t1 - 0.006, gMul);
      voiceGain.gain.linearRampToValueAtTime(1.12, t0 + 0.010);
      voiceGain.gain.setValueAtTime(1.06, t1 - 0.008);
      noiseGain.gain.linearRampToValueAtTime(0, t0 + 0.006);
      glottal.frequency.exponentialRampToValueAtTime(clampHz(f0Now * 0.98, nyquist), t1);
    } else if (spec.m === 6) {
      // Trilled r: 24 Hz amplitude modulation tap (period ~41.7 ms).
      const f = p.soft ? spec.sf : spec.f;
      const gMul = p.soft ? [0.90, 0.78, 0.65] : [0.90, 0.65, 0.55];
      rampFormants(f, t0 + 0.014, gMul);
      rampFormants(f, t1 - 0.006, gMul);
      noiseGain.gain.linearRampToValueAtTime(0, t0 + 0.006);

      const halfPeriod = 0.5 / 24;
      let tr = t0;
      let low = true;
      while (tr < t1 - 0.004) {
        const nextTr = Math.min(t1, tr + halfPeriod);
        voiceGain.gain.linearRampToValueAtTime(low ? 0.22 : 1.15, nextTr);
        low = !low;
        tr = nextTr;
      }
      glottal.frequency.exponentialRampToValueAtTime(clampHz(f0Now * 0.98, nyquist), t1);
    } else if (spec.m === 7) {
      // Palatal glide j: 290/2350 Hz.
      const f = spec.f;
      rampFormants(f, t0 + 0.016, [0.95, 1.0, 0.95]);
      rampFormants(f, t1 - 0.006, [0.95, 1.0, 0.95]);
      voiceGain.gain.linearRampToValueAtTime(1.15, t0 + 0.012);
      voiceGain.gain.setValueAtTime(1.08, t1 - 0.008);
      noiseGain.gain.linearRampToValueAtTime(0, t0 + 0.006);
      glottal.frequency.exponentialRampToValueAtTime(clampHz(f0Now * 1.01, nyquist), t1);
    }

    cursor = t1;
  }

  // Gentle trailing silence to finish cleanly without clicks.
  const endTime = startTime + totalDur + 0.04;
  voiceGain.gain.linearRampToValueAtTime(0, startTime + totalDur + 0.015);
  noiseGain.gain.linearRampToValueAtTime(0, startTime + totalDur + 0.010);

  glottal.start(startTime);
  vibrato.start(startTime);
  noiseSrc.start(startTime);

  glottal.stop(endTime);
  vibrato.stop(endTime);
  noiseSrc.stop(endTime);

  const sources = [glottal, vibrato, noiseSrc];
  const timer = setTimeout(() => {
    if (activeUtterance && activeUtterance.gen === gen) {
      const done = activeUtterance;
      activeUtterance = null;
      setBtnPressed(done.btn, false);
      try {
        done.uttGain.disconnect();
      } catch (_) {
        // Already disconnected.
      }
    }
  }, Math.ceil((totalDur + 0.075) * 1000));

  activeUtterance = { gen, btn, ctx, uttGain, sources, timer };
}

export function stopSpeaking() {
  activeGen += 1;
  cancelActive(0.02);
}

export function speakRuthenian(text, btn = null) {
  const sameBtnPlaying = Boolean(btn && activeUtterance && activeUtterance.btn === btn);
  stopSpeaking();
  if (sameBtnPlaying) return false;

  const phones = parsePhones(text);
  if (phones.length === 0) {
    setBtnPressed(btn, false);
    return false;
  }

  const ctx = ensureAudio();
  if (!ctx) {
    setBtnPressed(btn, false);
    return false;
  }

  const gen = activeGen;
  const isQuestion = typeof text === 'string' && text.trim().endsWith('?');
  setBtnPressed(btn, true);
  activeUtterance = { gen, btn, ctx, uttGain: null, sources: [], timer: null };

  const start = () => scheduleUtterance(ctx, phones, isQuestion, gen, btn);
  if (ctx.state === 'suspended') {
    ctx.resume().then(start, () => {
      if (activeUtterance && activeUtterance.gen === gen) {
        activeUtterance = null;
        setBtnPressed(btn, false);
      }
    });
  } else {
    start();
  }
  return true;
}
