// Slovnik — Grammar appendix
// The grammar as the code states it. Everything shown here is read from
// ./grammatika/grammatika.json, which `cargo run -p ruthenian-grammar` writes
// from the doc comments and declarations of the language crates.

import { buildLiveParadigmHtml, gramLabel, LAYER_RANK } from './article.js';
import { articleHash } from './data.js';
import { syntaxIssueText } from './special.js';
import { appendixHash, t } from './strings.js';

const KIND_KEYS = [
  'fn', 'const', 'static', 'struct', 'enum', 'variant', 'field', 'rule',
  'type', 'trait', 'mod', 'macro', 'impl',
];

function posText(ctx, pos) {
  const k = pos === 'adjective' ? 'adj' : pos;
  return ctx.posLabel ? ctx.posLabel(k) : gramLabel(pos);
}

function stepList(steps, esc, clickable = false) {
  if (!Array.isArray(steps) || !steps.length) return '';
  return `<ol class="def-list">${steps.map((st) => {
    const label = st.law || st.rule || '';
    const head = clickable
      ? `<button type="button" data-law="${esc(label)}">${esc(label)}</button>`
      : `<span class="dim">${esc(label)}</span>`;
    return `<li class="mono">${head}: ${esc(st.before)} → <b class="${clickable ? 'gold' : 'bone'}">${esc(st.after)}</b></li>`;
  }).join('')}</ol>`;
}

async function renderParadigmProbe(ctx, pos, val, flash, opts = {}) {
  const { esc } = ctx;
  const html = await buildLiveParadigmHtml(ctx, pos, val, { ...opts, flash });
  if (!html) return `<div class="err-box">${esc(t('morph.err_build', { val }))}</div>`;
  return `<div data-pos="${esc(pos)}" data-word="${esc(val)}">${html}</div>`;
}

const PROBES = {
  noun: {
    title: () => t('article.live_paradigm'),
    btn: () => t('morph.build'),
    aria: () => t('morph.citation_aria'),
    presets: ['dom', 'golova', "noczj'", 'Drug'],
    run: (ctx, val, flash) => renderParadigmProbe(ctx, 'noun', val, flash),
  },
  verb: {
    title: () => t('article.live_paradigm'),
    btn: () => t('morph.build'),
    aria: () => t('morph.citation_aria'),
    presets: ['czitatj', "pisatj'", 'njesti', 'bytj'],
    run: (ctx, val, flash) => renderParadigmProbe(ctx, 'verb', val, flash),
  },
  adjective: {
    title: () => t('article.live_paradigm'),
    btn: () => t('morph.build'),
    aria: () => t('morph.citation_aria'),
    presets: ['dobryj', 'novyj', 'svjetlyj', 'sladkij'],
    run: (ctx, val, flash) => renderParadigmProbe(ctx, 'adj', val, flash),
  },
  numeral: {
    title: () => t('article.live_paradigm'),
    btn: () => t('morph.build'),
    aria: () => t('morph.citation_aria'),
    presets: ['2', '5', '21', '1988'],
    run: async (ctx, val, flash) => {
      const n = Number(val);
      if (!/^\d+$/.test(val) || !Number.isSafeInteger(n)) {
        return `<div class="err-box">${ctx.esc(t('morph.err_build', { val }))}</div>`;
      }
      return renderParadigmProbe(ctx, 'numeral', String(n), flash);
    },
  },
  pronoun: {
    title: () => t('article.live_paradigm'),
    btn: () => t('morph.build'),
    aria: () => t('morph.citation_aria'),
    presets: ['personal', 'this', 'moj', 'who'],
    chipLabel: (v) => t(`morph.pron.${v}`),
    run: (ctx, val, flash) => renderParadigmProbe(ctx, 'pronoun', val, flash, {
      kind: val,
      person: 1,
      number: val === 'personal' ? 'du' : 'sg',
    }),
  },
  psl: {
    title: () => t('phon.psl_heading'),
    btn: () => t('phon.derive_btn'),
    aria: () => t('phon.psl_aria'),
    presets: ['*golvà', '*gordъ', '*svěťa', '*noťь'],
    run: async (ctx, val) => {
      const { esc } = ctx;
      const res = await ctx.wasm.call('derive_psl', { proto: val });
      const outW = res.trace?.output || '—';
      const ocs = res.doublet?.eligible && res.doublet.learned !== outW ? res.doublet.learned : null;
      return `
        <div class="said-box">
          ${esc(t('ui.lang.qru'))}: <a class="wikilink" href="${articleHash(outW)}">${esc(outW)}</a>
          ${ocs ? ` · ${esc(t('phon.doublet_lbl'))}: <a class="wikilink" href="${articleHash(ocs)}">${esc(ocs)}</a>` : ''}
        </div>
        <div class="meta-strip">
          <span><span class="dim">${esc(t('ui.lang.ru'))}:</span> <b class="bone">${esc(res.russian || '—')}</b></span>
          <span><span class="dim">${esc(t('ui.lang.uk'))}:</span> <b class="bone">${esc(res.ukrainian || '—')}</b></span>
          <span><span class="dim">${esc(t('ui.lang.pl'))}:</span> <b class="bone">${esc(res.polish || '—')}</b></span>
        </div>
        ${stepList(res.steps, esc, true)}`;
    },
  },
  ocs_doublet: {
    title: () => t('phon.doublet_lbl'),
    btn: () => t('phon.derive_btn'),
    aria: () => t('morph.citation_aria'),
    presets: ['golova', 'gorod', 'svjetcza', 'moloko'],
    run: async (ctx, val) => {
      const { esc } = ctx;
      const res = await ctx.wasm.call('ocs_doublet', { word: val });
      return `
        <div class="said-box">
          <a class="wikilink" href="${articleHash(res.native)}">${esc(res.native)}</a> →
          <a class="wikilink" href="${articleHash(res.learned)}">${esc(res.learned)}</a>
          <span class="dim"> · ${esc(res.eligible ? t('common.yes') : t('common.no'))}</span>
        </div>
        ${stepList(res.steps, esc)}`;
    },
  },
  loans: {
    title: () => t('ui.layer.Layer3LearnedLoan'),
    btn: () => t('phon.derive_btn'),
    aria: () => t('morph.citation_aria'),
    presets: ['natio', 'systema', 'philosophia'],
    run: async (ctx, val, flash) => {
      const { esc } = ctx;
      const res = await ctx.wasm.call('adapt_loan', { source_lang: 'la', lemma: val, pos: 'noun' });
      const a = res.adaptation || {};
      const outW = a.ruthenian || '—';
      const para = res.paradigm
        ? await buildLiveParadigmHtml(ctx, 'noun', outW, { table: res.paradigm, flash })
        : '';
      return `
        <div class="said-box">
          ${esc(t('ui.lang.la'))}: <code>${esc(val)}</code> →
          ${esc(t('ui.lang.qru'))}: <a class="wikilink" href="${articleHash(outW)}">${esc(outW)}</a>
        </div>
        <div class="meta-strip">
          ${a.gender ? `<span><span class="dim">${esc(t('article.col_gender'))}:</span> <b class="bone">${esc(gramLabel(a.gender))}</b></span>` : ''}
          ${a.declension ? `<span><span class="dim">${esc(t('article.declension'))}:</span> <b class="gold">${esc(a.declension)}</b></span>` : ''}
        </div>
        ${stepList(a.steps, esc)}
        ${para ? `<div data-pos="noun" data-word="${esc(outW)}">${para}</div>` : ''}`;
    },
  },
  phonetics: {
    title: () => t('phon.ortho_heading'),
    btn: () => t('phon.check_btn'),
    aria: () => t('phon.ortho_aria'),
    presets: ['svjetcza', 'golova', "pod'jezd", 'moloko'],
    run: async (ctx, val) => {
      const { esc } = ctx;
      const words = val.split(/\s+/).map((w) => w.replace(/[^A-Za-z']/g, '')).filter(Boolean).slice(0, 16);
      if (!words.length) return `<div class="err-box">${esc(t('morph.err_build', { val }))}</div>`;
      const parts = await Promise.all(words.map((w) => ctx.wasm.call('syllabify', { word: w })));
      const ok = parts.every((ph) => ph.phonotactics?.valid);
      const issues = parts.flatMap((ph) => (ph.phonotactics?.issues || []).map((it) => `${ph.word}: ${it}`));
      return `
        <div class="${ok ? 'said-box' : 'err-box'}">
          ${esc(t('phon.syllables_lbl'))}: <span class="gold">${esc(parts.map((ph) => (ph.syllables || []).join('·')).join(' ') || '—')}</span>
        </div>
        <div class="meta-strip">
          <span>${esc(t('phon.phonotactics_lbl'))}: <b class="${ok ? 'bone' : 'copper'}">${esc(ok ? t('phon.valid_short') : t('phon.invalid_short'))}</b></span>
        </div>
        ${issues.length ? `<ul class="gram-list">${issues.map((it) => `<li class="mono dim">${esc(it)}</li>`).join('')}</ul>` : ''}`;
    },
  },
  playground: {
    dual: true,
    title: () => t('article.sound_laws_link'),
    btn: () => t('phon.derive_btn'),
    aria: () => t('phon.psl_aria'),
    presets: [
      { label: 'k => cz / _ i', rules: 'pal: k => cz / _ i', value: 'ruki boki' },
      { label: 'g => zz / _ i', rules: 'pal: g => zz / _ i', value: 'nogi bogi' },
      { label: 'k => g', rules: 'shift: k => g', value: 'kolo ruka' },
    ],
    run: async (ctx, val, _flash, rules) => {
      const { esc } = ctx;
      const words = val.split(/\s+/).filter(Boolean);
      if (!rules.trim() || !words.length) return `<div class="err-box">${esc(t('phon.psl_err'))}</div>`;
      const res = await ctx.wasm.call('run_rule_playground', { rules_text: rules, words });
      const rows = res.results || [];
      return `
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>${esc(t('common.word'))}</th><th>${esc(t('ui.lang.qru'))}</th><th>${esc(t('grammar.kind.rule'))}</th></tr></thead>
          <tbody>${rows.map((r) => `
            <tr>
              <td class="mono">${esc(r.input)}</td>
              <td class="mono gold"><b>${esc(r.output)}</b></td>
              <td class="mono dim">${esc((r.steps || []).map((st) => `${st.rule}: ${st.before} → ${st.after}`).join('; ') || '—')}</td>
            </tr>`).join('')}
          </tbody>
        </table></div>`;
    },
  },
  syntax: {
    title: () => t('syntax.heading'),
    btn: () => t('phon.check_btn'),
    aria: () => t('syntax.input_aria'),
    presets: ['ta dobraja kniga', '*ta dobra kniga', '*iz domogo', '*dva doma jesut'],
    run: async (ctx, val) => {
      const { esc } = ctx;
      const clean = val.replace(/^\*+/, '').trim();
      if (!clean) return '';
      const res = await ctx.wasm.call('syntax_check', { sentence: clean });
      const issues = res.issues || [];
      const tokens = res.tokens || [];
      const bad = new Set(issues.map((it) => it.index));
      const msgs = issues.map((it) => ({
        word: tokens[it.index] || '',
        text: syntaxIssueText(it.code),
      }));
      return `
        <p>${tokens.map((tk, i) => (bad.has(i)
          ? `<b class="copper">${esc(tk)}</b>`
          : `<a class="wikilink" href="${articleHash(tk)}">${esc(tk)}</a>`)).join(' ')}</p>
        <div class="${msgs.length ? 'err-box' : 'said-box'}">
          ${msgs.length
            ? msgs.map((m) => `<div>✗ <b>${esc(m.word)}</b>: ${esc(m.text)}</div>`).join('')
            : esc(t('syntax.ok'))}
        </div>`;
    },
  },
  analyze: {
    title: () => t('morph.analyze_heading'),
    btn: () => t('morph.analyze_btn'),
    aria: () => t('morph.analyze_aria'),
    presets: ['doma', 'golova', 'svjetcza', 'dobryj'],
    run: async (ctx, val) => {
      const { esc } = ctx;
      const all = await ctx.wasm.call('analyze_form', { surface: val });
      if (!all.length) return `<p class="dim">${esc(t('morph.analyze_empty'))}</p>`;
      const lemmas = [...new Set(all.map((r) => r.lemma))];
      const known = ctx.data?.loadEntry
        ? new Map(await Promise.all(lemmas.map(async (l) =>
          [l, (await ctx.data.loadEntry(l).catch(() => [])).filter((e) => e.word === l)])))
        : new Map();
      const posKey = (p) => (p === 'adjective' ? 'adj' : p);
      const rankOf = (r) => Math.min(99, ...(known.get(r.lemma) || [])
        .filter((e) => e.pos === posKey(r.pos))
        .map((e) => LAYER_RANK[e.provenance?.layer_short] ?? 50));
      const groups = new Map();
      for (const r of all) {
        const key = `${r.lemma}|${r.pos}`;
        if (!groups.has(key)) groups.set(key, { lemma: r.lemma, pos: r.pos, rank: rankOf(r), feats: [] });
        const feat = [r.case, r.number, r.gender, r.person].map((v) => gramLabel(v)).filter(Boolean).join(' ');
        if (feat && !groups.get(key).feats.includes(feat)) groups.get(key).feats.push(feat);
      }
      const ranked = [...groups.values()].sort((x, y) => x.rank - y.rank);
      const best = ranked.length ? ranked[0].rank : 99;
      const attested = ranked.filter((g) => g.rank < 99 && (best >= 6 || g.rank < 6));
      const list = attested.length ? attested : ranked;
      return `${attested.length ? '' : `<p class="dim">${esc(t('morph.analyze_unattested'))}</p>`}<div class="scroll-x"><table class="wikitable">
        <thead><tr><th>${esc(t('morph.col_stem'))}</th><th>${esc(t('common.pos'))}</th><th>${esc(t('morph.col_forms'))}</th></tr></thead>
        <tbody>${list.slice(0, 8).map((g) => `
          <tr>
            <td><a class="wikilink" href="${articleHash(g.lemma)}"><b>${esc(g.lemma)}</b></a></td>
            <td>${esc(posText(ctx, g.pos))}</td>
            <td class="dim">${esc(g.feats.slice(0, 6).join(' · '))}${g.feats.length > 6 ? ' …' : ''}</td>
          </tr>`).join('')}
        </tbody>
      </table></div>`;
    },
  },
  derive: {
    title: () => t('ui.layer.Layer2DerivationReplay'),
    btn: () => t('phon.derive_btn'),
    aria: () => t('morph.citation_aria'),
    presets: ['pjekti', 'idti', 'dom', 'golova'],
    run: async (ctx, val) => {
      const { esc, fmtNum } = ctx;
      const rows = await ctx.wasm.call('derive_root', { root: val, steps: 2 });
      if (!rows.length) return `<p class="dim">${esc(t('morph.analyze_empty'))}</p>`;
      // The grammar says a word is possible; only the dictionary says it is attested.
      const attested = await Promise.all(rows.map((d) => ctx.data.loadEntry(d.word).then((es) => es.some((e) => e.word === d.word), () => false)));
      const groups = new Map();
      rows.forEach((d, i) => {
        if (!groups.has(d.pos)) groups.set(d.pos, []);
        groups.get(d.pos).push({ ...d, attested: attested[i] });
      });
      return `
        <p class="dim">${esc(t('search.found_count', { n: fmtNum(rows.length) }))} · * ${esc(t('morph.derive_possible'))}</p>
        ${[...groups].map(([pos, words]) => `
          <details class="wiki-box" open><summary>${esc(posText(ctx, pos))} (${fmtNum(words.length)})</summary><div class="box-body">
            ${words.sort((a, b) => Number(b.attested) - Number(a.attested) || a.step - b.step).map((d) => (
              `<span title="${esc(`${d.source} ${d.rule}`)}">${d.attested ? '' : '*'}<a class="wikilink" href="${articleHash(d.word)}">${esc(d.word)}</a></span>`)).join(' · ')}
          </div></details>`).join('')}`;
    },
  },
  alphabet: {
    title: () => t('rail.phonology_script'),
    btn: () => t('phon.derive_btn'),
    aria: () => t('phon.ortho_aria'),
    presets: ['подъезд', 'голова', 'свеча', 'svjetcza'],
    run: async (ctx, val) => {
      const { esc } = ctx;
      const toQru = /\p{Script=Cyrillic}/u.test(val);
      const direction = toQru ? 'to_qru' : 'from_qru';
      const res = await ctx.wasm.call('ortho_convert', { script: 'ru', direction, text: val });
      const out = res.output || '—';
      const outHtml = toQru && !/\s/.test(out)
        ? `<a class="wikilink" href="${articleHash(out)}">${esc(out)}</a>`
        : `<b class="gold">${esc(out)}</b>`;
      return `
        <div class="said-box"><code>${esc(val)}</code> → ${outHtml}</div>
        <div class="meta-strip">
          <span><span class="dim">⇄</span> <code class="bone">${esc(res.round_trip || '—')}</code></span>
          <span><b class="${res.exact ? 'gold' : 'copper'}">${esc(res.exact ? t('phon.valid_short') : t('phon.invalid_short'))}</b></span>
        </div>`;
    },
  },
};

function renderProbeBox(probe, esc) {
  const first = probe.presets[0];
  const initVal = typeof first === 'string' ? first : first.value;
  const chips = probe.presets.map((p, i) => {
    const label = typeof p === 'string' ? (probe.chipLabel ? probe.chipLabel(p) : p) : p.label;
    return `<button type="button" data-idx="${i}">${esc(label)}</button>`;
  }).join('');
  return `
    <details class="wiki-box" open id="gram-probe">
      <summary>${esc(probe.title())} · VASM</summary>
      <div class="box-body">
        <div class="chips" id="gp-pre">${chips}</div>
        ${probe.dual ? `<div class="form-row"><textarea id="gp-rules" rows="2" aria-label="${esc(probe.aria())}">${esc(first.rules)}</textarea></div>` : ''}
        <div class="form-row">
          <input id="gp-in" type="text" value="${esc(initVal)}" style="flex:1;min-width:180px" aria-label="${esc(probe.dual ? t('common.word') : probe.aria())}" />
          <button type="button" class="btn" id="gp-go">${esc(probe.btn())}</button>
        </div>
        <div id="gp-out"></div>
      </div>
    </details>`;
}

async function mountProbe(container, ctx, probe) {
  const { esc } = ctx;
  const inp = container.querySelector('#gp-in');
  const rulesEl = container.querySelector('#gp-rules');
  const out = container.querySelector('#gp-out');
  const pre = container.querySelector('#gp-pre');
  const go = container.querySelector('#gp-go');
  if (!inp || !out) return;

  let seq = 0;
  async function run(flash = false) {
    const mySeq = ++seq;
    const val = inp.value.trim();
    const rules = rulesEl ? rulesEl.value : '';
    if (!val) {
      out.innerHTML = '';
      return;
    }
    if (!ctx.wasm) {
      out.innerHTML = `<div class="err-box">${esc(t('wasm.err_uninit'))}</div>`;
      return;
    }
    try {
      const html = await probe.run(ctx, val, flash, rules);
      if (mySeq === seq && out.isConnected) out.innerHTML = html;
    } catch {
      if (mySeq === seq && out.isConnected) {
        out.innerHTML = `<div class="err-box">${esc(t('morph.err_build', { val }))}</div>`;
      }
    }
  }

  pre.onclick = (e) => {
    const idx = e.target.dataset?.idx;
    if (idx === undefined) return;
    const p = probe.presets[Number(idx)];
    if (!p) return;
    if (typeof p === 'string') {
      inp.value = p;
    } else {
      inp.value = p.value;
      if (rulesEl) rulesEl.value = p.rules;
    }
    run(true);
  };
  go.onclick = () => run(true);
  inp.onkeydown = (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      run(true);
    }
  };
  await run(false);
}

function kindLabel(kind) {
  return KIND_KEYS.includes(kind) ? t(`grammar.kind.${kind}`) : kind;
}

let grammarPromise = null;
export function loadGrammar() {
  grammarPromise ||= fetch('./grammatika/grammatika.json').then((r) => {
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
    return r.json();
  });
  return grammarPromise;
}

const moduleId = (m) => `${m.krate}/${m.file.replace(/\.rs$/, '')}`;
const firstLine = (doc) => (doc || '').split('\n').find((l) => l.trim() && !l.startsWith('#'))?.trim() || '';

// Inline Markdown of a doc comment: code spans, links, emphasis.
function inline(text, esc) {
  const out = [];
  const re = /`([^`]+)`|\[`?([^\]`]+)`?\](?:\(([^)]+)\))?|\*\*([^*]+)\*\*|\*([^*\s][^*]*)\*/g;
  let at = 0;
  for (let m = re.exec(text); m; m = re.exec(text)) {
    out.push(esc(text.slice(at, m.index)));
    if (m[1] !== undefined) out.push(`<code>${esc(m[1])}</code>`);
    else if (m[2] !== undefined) {
      out.push(m[3] && /^https?:/.test(m[3])
        ? `<a href="${esc(m[3])}" rel="noopener">${esc(m[2])}</a>`
        : `<code>${esc(m[2])}</code>`);
    } else if (m[4] !== undefined) out.push(`<b class="bone">${inline(m[4], esc)}</b>`);
    else out.push(`<i>${inline(m[5], esc)}</i>`);
    at = m.index + m[0].length;
  }
  out.push(esc(text.slice(at)));
  return out.join('');
}

// Block Markdown of a doc comment: headings, paragraphs, lists, tables, fenced code.
export function renderDoc(doc, esc) {
  const lines = String(doc || '').split('\n');
  const html = [];
  let i = 0;
  const isTable = (l) => /^\s*\|.*\|\s*$/.test(l);
  const isItem = (l) => /^\s*(?:[-*]|\d+\.)\s+/.test(l);
  while (i < lines.length) {
    const line = lines[i];
    if (!line.trim()) { i += 1; continue; }
    if (line.trim().startsWith('```')) {
      const body = [];
      i += 1;
      while (i < lines.length && !lines[i].trim().startsWith('```')) { body.push(lines[i]); i += 1; }
      i += 1;
      html.push(`<pre class="gram-code">${esc(body.filter((l) => !l.startsWith('# ')).join('\n'))}</pre>`);
    } else if (/^#{1,4}\s/.test(line)) {
      html.push(`<h4 class="wiki-h3">${inline(line.replace(/^#+\s*/, ''), esc)}</h4>`);
      i += 1;
    } else if (isTable(line)) {
      const rows = [];
      while (i < lines.length && isTable(lines[i])) { rows.push(lines[i]); i += 1; }
      const cells = (r) => r.trim().replace(/^\||\|$/g, '').split('|').map((c) => c.trim());
      const body = rows.filter((r) => !/^\s*\|[\s:|-]+\|\s*$/.test(r));
      const [head, ...rest] = body;
      html.push(`<div class="scroll-x"><table class="wikitable"><thead><tr>${cells(head).map((c) => `<th>${inline(c, esc)}</th>`).join('')}</tr></thead><tbody>${rest.map((r) => `<tr>${cells(r).map((c) => `<td>${inline(c, esc)}</td>`).join('')}</tr>`).join('')}</tbody></table></div>`);
    } else if (isItem(line)) {
      const ordered = /^\s*\d+\./.test(line);
      const items = [];
      while (i < lines.length && (isItem(lines[i]) || (lines[i].trim() && /^\s{2,}/.test(lines[i]) && items.length))) {
        if (isItem(lines[i])) items.push(lines[i].replace(/^\s*(?:[-*]|\d+\.)\s+/, ''));
        else items[items.length - 1] += ` ${lines[i].trim()}`;
        i += 1;
      }
      html.push(`<${ordered ? 'ol' : 'ul'} class="gram-list">${items.map((it) => `<li>${inline(it, esc)}</li>`).join('')}</${ordered ? 'ol' : 'ul'}>`);
    } else {
      const para = [];
      while (i < lines.length && lines[i].trim() && !lines[i].trim().startsWith('```') && !/^#{1,4}\s/.test(lines[i]) && !isTable(lines[i]) && !isItem(lines[i])) {
        para.push(lines[i].trim());
        i += 1;
      }
      html.push(`<p>${inline(para.join(' '), esc)}</p>`);
    }
  }
  return html.join('');
}

function renderEntry(e, esc) {
  const code = e.kind === 'fn'
    ? `<details class="gram-fn"><summary><code>${esc(e.code.split('\n')[0].replace(/\s*\{\s*$/, ''))}</code></summary><pre class="gram-code">${esc(e.code)}</pre></details>`
    : `<pre class="gram-code">${esc(e.code)}</pre>`;
  return `
    <section class="gram-entry depth-${e.depth}" id="g-${esc(e.name)}-${e.line}">
      <h3 class="gram-name"><span class="dim">${esc(kindLabel(e.kind))}</span> <code>${esc(e.name)}</code></h3>
      ${e.doc ? `<div class="gram-doc">${renderDoc(e.doc, esc)}</div>` : `<p class="copper">${esc(t('grammar.no_comment'))}</p>`}
      ${code}
    </section>`;
}

/// The index of the grammar, or one module of it.
export async function renderGrammar(container, ctx, param) {
  const { esc, fmtNum } = ctx;
  const gramBase = appendixHash('grammatika');
  const gramTitle = t('route.title.grammatika');
  let modules;
  try {
    modules = await loadGrammar();
  } catch {
    container.innerHTML = `<h1 class="article-title"><span>${esc(gramTitle)}</span></h1><div class="err-box">${esc(t('grammar.load_failed'))}</div>`;
    return;
  }
  const chosen = param ? modules.find((m) => moduleId(m) === param) : null;

  if (chosen) {
    const id = moduleId(chosen);
    const modName = chosen.file.replace(/\.rs$/, '');
    const probe = Object.hasOwn(PROBES, modName) ? PROBES[modName] : null;
    const at = modules.indexOf(chosen);
    const link = (m, label) => (m ? `<a href="${gramBase}/${esc(moduleId(m))}">${label} ${esc(moduleId(m))}</a>` : '');
    container.innerHTML = `
      <h1 class="article-title"><span>${esc(id)}</span><span class="layer-tag">${fmtNum(chosen.entries.length)}</span></h1>
      <div class="article-sub"><a href="${gramBase}">${esc(t('rail.grammar'))}</a> · <code>crates/${esc(chosen.krate)}/src/${esc(chosen.file)}</code></div>
      <div class="gram-doc gram-module">${renderDoc(chosen.doc, esc)}</div>
      ${probe ? renderProbeBox(probe, esc) : ''}
      ${chosen.entries.map((e) => renderEntry(e, esc)).join('')}
      <p class="gram-nav">${link(modules[at - 1], '←')} ${link(modules[at + 1], '→')}</p>`;
    if (probe) await mountProbe(container, ctx, probe);
    return;
  }

  const crates = [...new Set(modules.map((m) => m.krate))];
  const total = modules.reduce((n, m) => n + m.entries.length, 0);
  container.innerHTML = `
    <h1 class="article-title"><span>${esc(gramTitle)}</span><span class="layer-tag">${fmtNum(total)}</span></h1>
    <div class="article-sub">${esc(firstLine(modules.find((m) => m.krate === 'ruthenian-core' && m.file === 'lib.rs')?.doc) || '')}</div>
    ${crates.map((k) => {
      const own = modules.filter((m) => m.krate === k);
      const lib = own.find((m) => m.file === 'lib.rs');
      return `
        <h2 class="wiki-h2"><code>${esc(k)}</code></h2>
        ${lib ? `<p>${inline(firstLine(lib.doc), esc)} <a href="${gramBase}/${esc(moduleId(lib))}">→</a></p>` : ''}
        <div class="scroll-x"><table class="wikitable">
          <tbody>${own.filter((m) => m !== lib).map((m) => `
            <tr>
              <th><a class="wikilink" href="${gramBase}/${esc(moduleId(m))}">${esc(m.file.replace(/\.rs$/, ''))}</a></th>
              <td>${inline(firstLine(m.doc), esc)}</td>
              <td class="dim">${fmtNum(m.entries.length)}</td>
            </tr>`).join('')}
          </tbody>
        </table></div>`;
    }).join('')}`;
}
