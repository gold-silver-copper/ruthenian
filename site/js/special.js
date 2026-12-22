// Slovnik — Special interactive WASM labs.
// Consolidates Search, Inflection/Morphology, Phonology/Orthography, and Syntax
// into 4 compact Wiktionary Special pages.

import { buildLiveParadigmHtml, gramLabel, LAYER_RANK, layerBadgeClass, renderAblationStrip, wikilinkText } from './article.js';
import { articleHash, articleLabel } from './data.js';
import { renderKornjeslovSpecial } from './kornjeslov.js';
import { renderCore } from './etymon.js';
import { renderRootSpecial } from './root.js';
import { specialHash, specialKey, t } from './strings.js';

const fmtFeature = (v) => gramLabel(v, true);

const SYNTAX_CODES = new Set([
  'host', 'clitic', 'position', 'order', 'government', 'verb',
  'dual', 'pronoun', 'numeral', 'negation', 'definiteness', 'agreement',
]);

export function syntaxIssueText(code) {
  return SYNTAX_CODES.has(code) ? t(`syntax.issue.${code}`) : t('syntax.issue.fallback');
}

function segmentRuthenianGraphemes(text) {
  const out = [];
  const s = String(text || '');
  let i = 0;
  while (i < s.length) {
    const rest = s.slice(i);
    const low = rest.toLowerCase();
    if (low.startsWith('szcz')) { out.push(rest.slice(0, 4)); i += 4; continue; }
    if (/^(cz|sz|zz|ja|je|ji|jo|ju|jy)/.test(low)) { out.push(rest.slice(0, 2)); i += 2; continue; }
    out.push(s[i]);
    i += 1;
  }
  return out;
}

function validateRuthenianAscii(text) {
  const bad = [];
  for (const ch of String(text || '')) {
    const ok = /[A-PR-VYZ'0-9\s.,;:!?()\-—–/]/i.test(ch);
    if (!ok) bad.push(ch);
  }
  const doubled = /''/.test(text);
  const badHush = /(cz|sz|zz|szcz)j[aeiouy]/i.test(text);
  return { valid: bad.length === 0 && !doubled && !badHush, bad: [...new Set(bad)], doubled, badHush };
}

export async function renderSpecial(container, ctx, tool, param) {
  const activeKey = ['poisk', 'sklonjenije', 'fonologija', 'sintaksis', 'kornjeslov', 'korjenj', 'jadro'].includes(tool)
    ? tool
    : specialKey(tool);

  ctx.setTabs?.([
    { label: t('route.special.poisk'), hash: specialHash('poisk'), active: activeKey === 'poisk' },
    { label: t('route.special.kornjeslov'), hash: specialHash('kornjeslov'), active: activeKey === 'kornjeslov' },
    { label: t('route.special.korjenj'), hash: specialHash('korjenj'), active: activeKey === 'korjenj' },
    { label: t('route.special.jadro'), hash: specialHash('jadro'), active: activeKey === 'jadro' },
    { label: t('route.special.sklonjenije'), hash: specialHash('sklonjenije'), active: activeKey === 'sklonjenije' },
    { label: t('route.special.fonologija'), hash: specialHash('fonologija'), active: activeKey === 'fonologija' },
    { label: t('route.special.sintaksis'), hash: specialHash('sintaksis'), active: activeKey === 'sintaksis' },
  ]);

  if (activeKey === 'poisk') {
    await renderSearchSpecial(container, ctx, param);
  } else if (activeKey === 'kornjeslov') {
    await renderKornjeslovSpecial(container, ctx, param);
  } else if (activeKey === 'korjenj') {
    await renderRootSpecial(container, ctx, param);
  } else if (activeKey === 'jadro') {
    await renderCore(container, ctx, param);
  } else if (activeKey === 'sklonjenije') {
    await renderMorphologySpecial(container, ctx, param);
  } else if (activeKey === 'fonologija') {
    await renderPhonologySpecial(container, ctx, param);
  } else if (activeKey === 'sintaksis') {
    await renderSyntaxSpecial(container, ctx, param);
  } else {
    await renderSearchSpecial(container, ctx, param);
  }
}

async function renderSearchSpecial(container, ctx, initialQuery) {
  const { esc, fmtNum } = ctx;
  const featured = await ctx.data.loadStation('featured_entries').catch(() => []);
  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('route.title.poisk'))}</span></h1>
    <div class="article-sub">${esc(t('search.sub'))}</div>
    <div class="form-row">
      <input id="sp-q" type="text" value="${esc(initialQuery || '')}" placeholder="${esc(t('search.placeholder'))}" style="flex:1;min-width:200px" />
      <button type="button" class="btn" id="sp-go">${esc(t('topbar.find'))}</button>
    </div>
    <div id="sp-results"></div>
    <h2 class="wiki-h2">${esc(t('search.featured_heading'))}</h2>
    <div class="scroll-x"><table class="wikitable">
      <thead><tr><th>${esc(t('common.word'))}</th><th>${esc(t('common.pos'))}</th><th>${esc(t('common.layer'))}</th><th>${esc(t('search.col_def'))}</th></tr></thead>
      <tbody>${featured.slice(0, 30).map((e) => `
        <tr>
          <td><a class="wikilink" href="${articleHash(e.word, e.h)}"><b>${esc(articleLabel(e.word, e.h))}</b></a></td>
          <td class="dim">${esc(e.pos_qru || ctx.posLabel(e.pos))}</td>
          <td><span class="layer-tag ${layerBadgeClass(e.provenance?.layer)}">${esc(e.provenance?.layer_short || 'S1')}</span></td>
          <td>${esc(e.gloss || '—')}</td>
        </tr>`).join('')}
      </tbody>
    </table></div>
  `;

  const inp = container.querySelector('#sp-q');
  const box = container.querySelector('#sp-results');
  async function run() {
    const q = inp.value.trim();
    if (!q) { box.innerHTML = ''; return; }
    const rows = await ctx.data.search(q, 50);
    if (!rows.length) {
      box.innerHTML = `<p class="dim">${t('search.not_found', { q: `<code>${esc(q)}</code>` })} <a href="${articleHash(q)}">${esc(t('search.open_live'))}</a>.</p>`;
      return;
    }
    box.innerHTML = `
      <p class="dim">${esc(t('search.found_count', { n: fmtNum(rows.length) }))}</p>
      <div class="scroll-x"><table class="wikitable">
        <thead><tr><th>${esc(t('common.word'))}</th><th>${esc(t('common.pos'))}</th><th>${esc(t('common.layer'))}</th><th>${esc(t('search.col_def'))}</th></tr></thead>
        <tbody>${rows.map((r) => `
          <tr>
            <td><a class="wikilink" href="${articleHash(r.w, r.h)}"><b>${esc(articleLabel(r.w, r.h))}</b></a></td>
            <td class="dim">${esc(ctx.posLabel(r.p))}</td>
            <td><span class="layer-tag ${layerBadgeClass(r.l)}">${esc(r.l)}</span></td>
            <td>${esc(r.g || '—')}</td>
          </tr>`).join('')}
        </tbody>
      </table></div>`;
  }
  container.querySelector('#sp-go').onclick = run;
  inp.oninput = () => run();
  if (initialQuery) await run();
}

async function renderMorphologySpecial(container, ctx, param) {
  const { esc } = ctx;
  // Linguistic playground preset inputs (not interface prose).
  const presets = {
    noun: ['dom', 'Drug', 'drug', "noczj'", 'noczj', "sluga'", 'zzena', 'okno', 'polje', 'konj', 'golova'],
    adj: ['dobryj', 'novyj', 'svjetlyj', 'sladkij'],
    verb: ["pisatj'", 'czitatj', 'govoritj', 'vidjetj', 'njesti', 'mogti', 'idti', 'jesti', 'bytj'],
    pronoun: ['personal', 'clitic', 'reflexive', 'this', 'that', 'moj', 'tvoj', 'svoj', 'nasz', 'vasz', 'who', 'what', 'whose', 'which', 'what_kind', 'relative'],
    numeral: ['1', '2', '3', '4', '5', '11', '21', '1988'],
  };
  const posNames = {
    noun: t('gram.pos.Noun'),
    adj: t('gram.pos.Adjective'),
    verb: t('gram.pos.Verb'),
    pronoun: t('gram.pos.Pronoun'),
    numeral: t('gram.pos.Numeral'),
  };
  const pronNames = Object.fromEntries(
    presets.pronoun.map((k) => [k, t(`morph.pron.${k}`)])
  );

  let curPos = param && /(tj'?|[^aeiouy]ti|czj)$/.test(param) ? 'verb' : param && /[yi]j$/.test(param) ? 'adj' : 'noun';
  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('route.title.sklonjenije'))}</span><span class="layer-tag">VASM</span></h1>
    <div class="article-sub">${esc(t('morph.sub'))}</div>
    <div class="chips" id="m-pos-bar">${Object.entries(posNames).map(([k, v]) => `<button type="button" data-pos="${k}" class="${k === curPos ? 'btn active' : 'btn'}">${esc(v)}</button>`).join('')}</div>
    <div id="m-ctrl"></div>
    <div id="m-out"></div>
    <h2 class="wiki-h2">${esc(t('morph.analyze_heading'))}</h2>
    <div class="form-row">
      <input id="m-ana-in" type="text" value="doma" aria-label="${esc(t('morph.analyze_aria'))}" />
      <button type="button" class="btn" id="m-ana-go">${esc(t('morph.analyze_btn'))}</button>
    </div>
    <div id="m-ana-out"></div>
  `;

  const ctrl = container.querySelector('#m-ctrl');
  const out = container.querySelector('#m-out');

  async function selectPos(pos, initVal) {
    curPos = pos;
    container.querySelectorAll('#m-pos-bar button').forEach((b) => b.classList.toggle('active', b.dataset.pos === pos));
    ctrl.innerHTML = `
      ${pos !== 'pronoun' ? `<div class="chips" id="m-pre">${presets[pos].map((w) => `<button type="button">${esc(w)}</button>`).join('')}</div>` : ''}
      <div class="form-row">
        ${pos === 'pronoun'
          ? `<select id="m-kind">${presets.pronoun.map((k) => `<option value="${k}">${esc(pronNames[k])}</option>`).join('')}</select>
             <select id="m-person"><option value="First">${esc(t('gram.person.First'))}</option><option value="Second">${esc(t('gram.person.Second'))}</option><option value="Third" selected>${esc(t('gram.person.Third'))}</option></select>
             <select id="m-num"><option value="Singular">${esc(t('gram.number.Singular'))}</option><option value="Dual">${esc(t('gram.number.Dual'))}</option><option value="Plural">${esc(t('gram.number.Plural'))}</option></select>
             <select id="m-gen"><option value="Masculine">${esc(t('gram.gender.Masculine'))}</option><option value="Feminine">${esc(t('gram.gender.Feminine'))}</option><option value="Neuter">${esc(t('gram.gender.Neuter'))}</option></select>`
          : `<input id="m-val" type="text" value="${esc(initVal || presets[pos][0])}" aria-label="${esc(t('morph.citation_aria'))}" />`}
        ${pos === 'adj' ? `<select id="m-style"><option value="long">${esc(t('morph.style_long'))}</option><option value="short">${esc(t('morph.style_short'))}</option></select>` : ''}
        ${['adj', 'pronoun', 'numeral'].includes(pos) ? `<select id="m-anim"><option value="Inanimate">${esc(t('gram.anim.Inanimate'))}</option><option value="Animate">${esc(t('gram.anim.Animate'))}</option></select>` : ''}
        <button type="button" class="btn" id="m-run">${esc(t('morph.build'))}</button>
      </div>`;

    async function run(flash = false) {
      const val = ctrl.querySelector('#m-val')?.value.trim() || '';
      const html = await buildLiveParadigmHtml(ctx, pos, val, {
        kind: ctrl.querySelector('#m-kind')?.value,
        person: ctrl.querySelector('#m-person')?.value,
        number: ctrl.querySelector('#m-num')?.value,
        gender: ctrl.querySelector('#m-gen')?.value,
        style: ctrl.querySelector('#m-style')?.value,
        animacy: ctrl.querySelector('#m-anim')?.value,
        flash,
      });
      const hintKeys = { noun: 'morph.hint_noun', adj: 'morph.hint_adj', verb: 'morph.hint_verb', numeral: 'morph.hint_numeral' };
      const hint = hintKeys[pos] ? t(hintKeys[pos]) : '';
      out.innerHTML = html || `<div class="err-box">${t('morph.err_build', { val: `<code>${esc(val)}</code>` })} ${esc(hint)}</div>`;
    }
    ctrl.querySelector('#m-run').onclick = () => run(true);
    ctrl.querySelector('#m-pre')?.addEventListener('click', (e) => {
      if (e.target.tagName === 'BUTTON') {
        const inp = ctrl.querySelector('#m-val');
        if (inp) inp.value = e.target.textContent;
        run(true);
      }
    });
    ctrl.oninput = () => run(false);
    await run(false);
  }

  container.querySelector('#m-pos-bar').onclick = (e) => {
    const pos = e.target.dataset?.pos;
    if (pos) selectPos(pos);
  };
  await selectPos(curPos, param);

  const anaIn = container.querySelector('#m-ana-in');
  const anaOut = container.querySelector('#m-ana-out');
  async function runAnalyze() {
    try {
      const all = await ctx.wasm.call('analyze_form', { surface: anaIn.value.trim() });
      if (!all.length) {
        anaOut.innerHTML = `<p class="dim">${esc(t('morph.analyze_empty'))}</p>`;
        return;
      }
      const lemmas = [...new Set(all.map((r) => r.lemma))];
      const known = new Map(await Promise.all(lemmas.map(async (l) =>
        [l, (await ctx.data.loadEntry(l).catch(() => [])).filter((e) => e.word === l)])));
      const posKey = (p) => (p === 'adjective' ? 'adj' : p);
      const rankOf = (r) => Math.min(99, ...(known.get(r.lemma) || [])
        .filter((e) => e.pos === posKey(r.pos))
        .map((e) => LAYER_RANK[e.provenance?.layer_short] ?? 50));
      const groups = new Map();
      for (const r of all) {
        const key = `${r.lemma}|${r.pos}`;
        if (!groups.has(key)) groups.set(key, { lemma: r.lemma, pos: r.pos, rank: rankOf(r), feats: [] });
        const feat = [r.case, r.number, r.gender, r.person].map(fmtFeature).filter(Boolean).join(' ');
        if (feat && !groups.get(key).feats.includes(feat)) groups.get(key).feats.push(feat);
      }
      const ranked = [...groups.values()].sort((x, y) => x.rank - y.rank);
      const best = ranked.length ? ranked[0].rank : 99;
      const attested = ranked.filter((g) => g.rank < 99 && (best >= 6 || g.rank < 6));
      const list = attested.length ? attested : ranked;
      anaOut.innerHTML = `${attested.length ? '' : `<p class="dim">${esc(t('morph.analyze_unattested'))}</p>`}<div class="scroll-x"><table class="wikitable">
        <thead><tr><th>${esc(t('morph.col_stem'))}</th><th>${esc(t('common.pos'))}</th><th>${esc(t('morph.col_forms'))}</th></tr></thead>
        <tbody>${list.slice(0, 8).map((g) => `
          <tr>
            <td><a class="wikilink" href="${articleHash(g.lemma)}"><b>${esc(g.lemma)}</b></a></td>
            <td>${esc(fmtFeature(g.pos))}</td>
            <td class="dim">${esc(g.feats.slice(0, 6).join(' · '))}${g.feats.length > 6 ? ' …' : ''}</td>
          </tr>`).join('')}
        </tbody>
      </table></div>`;
    } catch {
      anaOut.innerHTML = `<div class="err-box">${esc(t('morph.analyze_err'))}</div>`;
    }
  }
  container.querySelector('#m-ana-go').onclick = runAnalyze;
  await runAnalyze();
}

async function renderPhonologySpecial(container, ctx, param) {
  const { esc } = ctx;
  // Linguistic playground preset inputs (not interface prose).
  const pslPresets = [
    { label: 'golova', psl: '*golvà' },
    { label: 'gorod', psl: '*gordъ' },
    { label: 'djenj', psl: '*dьnь' },
    { label: 'svjet', psl: '*světъ' },
    { label: 'svjetcza', psl: '*svěťa' },
    { label: 'mjedzza', psl: '*medja' },
    { label: 'noczj', psl: '*noťь' },
    { label: 'moloko', psl: '*melko' },
  ];
  const ortPresets = [
    'svjetcza',
    "sz'czi",
    'szczi',
    "pod'jezd",
    'V naczali sotvoril Bog njebo i zjemlju.',
  ];

  const loanPresets = [
    { lang: 'la', lemma: 'natio' },
    { lang: 'grc', lemma: 'logos' },
    { lang: 'sa', lemma: 'yoga' },
  ];
  const defaultRuleText = 'R1: g => h\nR2: o => a / _l';
  const defaultRuleWords = 'golova gorod moloko';

  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('route.title.fonologija'))}</span><span class="layer-tag">§2 · VASM</span></h1>
    <div class="article-sub">${esc(t('phon.sub'))}</div>

    <h2 class="wiki-h2">${esc(t('phon.psl_heading'))}</h2>
    <div class="chips" id="ph-psl-pre">${pslPresets.map((p, i) => `<button type="button" data-idx="${i}">${esc(p.label)}</button>`).join('')}</div>
    <div class="form-row">
      <input id="ph-psl-in" type="text" value="*golvà" aria-label="${esc(t('phon.psl_aria'))}" />
      <button type="button" class="btn" id="ph-psl-go">${esc(t('phon.derive_btn'))}</button>
    </div>
    <div id="ph-psl-out"></div>

    <h2 class="wiki-h2">${esc(t('phon.ortho_heading'))}</h2>
    <div class="chips" id="ph-ort-pre">${ortPresets.map((s) => `<button type="button">${esc(s)}</button>`).join('')}</div>
    <div class="form-row">
      <input id="ph-ort-in" type="text" value="${esc(param || ortPresets[0])}" style="flex:1;min-width:220px" aria-label="${esc(t('phon.ortho_aria'))}" />
      <button type="button" class="btn" id="ph-ort-go">${esc(t('phon.check_btn'))}</button>
    </div>
    <div id="ph-ort-out"></div>

    <details class="wiki-box">
      <summary>${esc(t('ui.layer.Layer3LearnedLoan'))}</summary>
      <div class="box-body">
        <div class="chips" id="ph-loan-pre">${loanPresets.map((p, i) => `<button type="button" data-idx="${i}">${esc(p.lemma)}</button>`).join('')}</div>
        <div class="form-row">
          <select id="ph-loan-lang" aria-label="${esc(t('appendix.typo.col_lang'))}">
            <option value="la">${esc(t('ui.lang.la'))}</option>
            <option value="grc">${esc(t('ui.lang.grc'))}</option>
            <option value="sa">${esc(t('ui.lang.sa'))}</option>
          </select>
          <input id="ph-loan-in" type="text" value="${esc(loanPresets[0].lemma)}" aria-label="${esc(t('morph.citation_aria'))}" />
          <button type="button" class="btn" id="ph-loan-go">${esc(t('phon.derive_btn'))}</button>
        </div>
        <div id="ph-loan-out"></div>
      </div>
    </details>

    <details class="wiki-box">
      <summary>${esc(t('article.sound_laws_link'))}</summary>
      <div class="box-body">
        <div class="form-row">
          <textarea id="ph-rule-txt" rows="2" aria-label="${esc(t('article.sound_laws_link'))}">${esc(defaultRuleText)}</textarea>
        </div>
        <div class="form-row">
          <input id="ph-rule-words" type="text" value="${esc(defaultRuleWords)}" style="flex:1;min-width:200px" aria-label="${esc(t('common.word'))}" />
          <button type="button" class="btn" id="ph-rule-go">${esc(t('phon.check_btn'))}</button>
        </div>
        <div id="ph-rule-out"></div>
      </div>
    </details>
  `;

  const pslIn = container.querySelector('#ph-psl-in');
  const pslOut = container.querySelector('#ph-psl-out');
  async function runPsl(proto) {
    try {
      const res = await ctx.wasm.call('derive_psl', { proto });
      const outW = res.trace?.output || '—';
      const ocs = res.doublet?.learned && res.doublet.learned !== outW ? res.doublet.learned : null;
      const stepsQru = (res.steps || []).map((st) => `${st.law}: ${st.before} → ${st.after}`);
      const cmpCols = [
        { lang: t('ui.lang.qru'), cell: `<a class="wikilink" href="${articleHash(outW)}"><b>${esc(outW)}</b></a>` },
        { lang: t('ui.lang.ru'), cell: esc(res.russian || '—') },
        { lang: t('ui.lang.uk'), cell: esc(res.ukrainian || '—') },
        { lang: t('ui.lang.pl'), cell: esc(res.polish || '—') },
      ];
      if (res.doublet?.learned) {
        cmpCols.push({
          lang: t('ui.lang.cu'),
          cell: `<a class="wikilink" href="${articleHash(res.doublet.learned)}">${esc(res.doublet.learned)}</a>`,
        });
      }
      pslOut.innerHTML = `
        <div class="said-box">
          ${esc(t('ui.lang.qru'))}: <a class="wikilink" href="${articleHash(outW)}">${esc(outW)}</a>
          <button type="button" class="mini-btn speak-btn" data-speak="${esc(outW)}" aria-pressed="false" aria-label="${esc(outW)}">♪</button>
          ${ocs ? ` · ${esc(t('phon.doublet_lbl'))}: <a class="wikilink" href="${articleHash(ocs)}">${esc(ocs)}</a>` : ''}
        </div>
        ${stepsQru.length ? `<ol class="def-list">${stepsQru.map((s) => `<li class="mono">${esc(s)}</li>`).join('')}</ol>` : ''}
        <div class="scroll-x"><table class="wikitable">
          <thead><tr>${cmpCols.map((c) => `<th>${esc(c.lang)}</th>`).join('')}</tr></thead>
          <tbody><tr>${cmpCols.map((c) => `<td>${c.cell}</td>`).join('')}</tr></tbody>
        </table></div>
        ${renderAblationStrip(proto, res.steps, esc)}`;
    } catch {
      pslOut.innerHTML = `<div class="err-box">${esc(t('phon.psl_err'))}</div>`;
    }
  }
  container.querySelector('#ph-psl-pre').onclick = (e) => {
    const i = e.target.dataset?.idx;
    if (i !== undefined) {
      pslIn.value = pslPresets[Number(i)].psl;
      runPsl(pslIn.value);
    }
  };
  container.querySelector('#ph-psl-go').onclick = () => runPsl(pslIn.value.trim());
  await runPsl(pslIn.value.trim());

  const ortIn = container.querySelector('#ph-ort-in');
  const ortOut = container.querySelector('#ph-ort-out');
  async function runOrtho() {
    const text = ortIn.value.trim();
    const v = validateRuthenianAscii(text);
    const graphemes = segmentRuthenianGraphemes(text);
    let phonHtml = '';
    const words = text.split(/\s+/).map((w) => w.replace(/[^A-Za-z']/g, '')).filter(Boolean).slice(0, 16);
    if (words.length && v.valid) {
      try {
        const parts = await Promise.all(words.map((w) => ctx.wasm.call('syllabify', { word: w })));
        const ok = parts.every((ph) => ph.phonotactics?.valid);
        phonHtml = `<div class="meta-strip">
          <span>${esc(t('phon.syllables_lbl'))}: <b>${esc(parts.map((ph) => (ph.syllables || []).join('·')).join(' ') || '—')}</b></span>
          <span>${esc(t('phon.phonotactics_lbl'))}: <b>${esc(ok ? t('phon.valid_short') : t('phon.invalid_short'))}</b></span>
        </div>`;
      } catch {
        phonHtml = '';
      }
    }
    const detail = `${v.badHush ? t('phon.ortho_bad_hush') : ''}${v.doubled ? t('phon.ortho_bad_dbl') : ''}`;
    ortOut.innerHTML = `
      <div class="${v.valid ? 'said-box' : 'err-box'}">
        ${esc(v.valid ? t('phon.ortho_ok') : t('phon.ortho_bad', { detail }))}
      </div>
      ${phonHtml}
      <div class="alphabet-grid">${graphemes.slice(0, 48).map((g) => `<span class="alpha-cell"><b>${esc(g === ' ' ? '·' : g)}</b></span>`).join('')}</div>`;
  }
  container.querySelector('#ph-ort-pre').onclick = (e) => {
    if (e.target.tagName === 'BUTTON') { ortIn.value = e.target.textContent; runOrtho(); }
  };
  container.querySelector('#ph-ort-go').onclick = runOrtho;
  ortIn.oninput = runOrtho;
  await runOrtho();

  const loanLang = container.querySelector('#ph-loan-lang');
  const loanIn = container.querySelector('#ph-loan-in');
  const loanOut = container.querySelector('#ph-loan-out');
  async function runLoan() {
    const lemma = loanIn.value.trim();
    if (!lemma) { loanOut.innerHTML = ''; return; }
    try {
      const res = await ctx.wasm.call('adapt_loan', {
        source_lang: loanLang.value,
        lemma,
        pos: 'noun',
      });
      const ad = res.adaptation || {};
      const outW = res.paradigm?.lemma || ad.ruthenian || '—';
      const paraHtml = res.paradigm
        ? await buildLiveParadigmHtml(ctx, 'noun', res.paradigm.lemma, { table: res.paradigm, flash: true })
        : '';
      const steps = (ad.steps || []).map((st) => `${st.rule}: ${st.before} → ${st.after}`);
      const meta = [ad.gender && fmtFeature(ad.gender), ad.declension].filter(Boolean).join(' · ');
      loanOut.innerHTML = `
        <div class="said-box">
          ${esc(t('ui.lang.qru'))}: <a class="wikilink" href="${articleHash(outW)}"><b>${esc(outW)}</b></a>
          ${meta ? ` · <span class="dim">${esc(meta)}</span>` : ''}
        </div>
        ${steps.length ? `<ol class="def-list">${steps.map((s) => `<li class="mono">${esc(s)}</li>`).join('')}</ol>` : ''}
        ${paraHtml}`;
    } catch {
      loanOut.innerHTML = `<div class="err-box">${t('morph.err_build', { val: `<code>${esc(lemma)}</code>` })}</div>`;
    }
  }
  container.querySelector('#ph-loan-pre').onclick = (e) => {
    const i = e.target.dataset?.idx;
    if (i !== undefined) {
      const p = loanPresets[Number(i)];
      loanLang.value = p.lang;
      loanIn.value = p.lemma;
      runLoan();
    }
  };
  loanLang.onchange = runLoan;
  container.querySelector('#ph-loan-go').onclick = runLoan;
  await runLoan();

  const ruleTxt = container.querySelector('#ph-rule-txt');
  const ruleWords = container.querySelector('#ph-rule-words');
  const ruleOut = container.querySelector('#ph-rule-out');
  async function runRules() {
    const words = ruleWords.value.trim().split(/[\s,]+/).filter(Boolean);
    if (!words.length) { ruleOut.innerHTML = ''; return; }
    try {
      const res = await ctx.wasm.call('run_rule_playground', {
        rules_text: ruleTxt.value,
        words,
      });
      const rows = res.results || [];
      ruleOut.innerHTML = `<div class="scroll-x"><table class="wikitable">
        <thead><tr><th>${esc(t('common.word'))}</th><th>→</th><th>${esc(t('article.tab_law'))}</th></tr></thead>
        <tbody>${rows.map((r) => `
          <tr>
            <td class="mono">${esc(r.input)}</td>
            <td class="mono"><a class="wikilink" href="${articleHash(r.output)}"><b>${esc(r.output)}</b></a></td>
            <td class="dim mono">${esc((r.steps || []).map((st) => `${st.rule}: ${st.before} → ${st.after}`).join(' · ') || '—')}</td>
          </tr>`).join('')}
        </tbody>
      </table></div>`;
    } catch (err) {
      ruleOut.innerHTML = `<div class="err-box">${esc(err?.message || t('phon.psl_err'))}</div>`;
    }
  }
  container.querySelector('#ph-rule-go').onclick = runRules;
  await runRules();
}

async function renderSyntaxSpecial(container, ctx, param) {
  const { esc } = ctx;
  // Linguistic playground preset sentences (including ungrammatical `*` contrast pairs).
  const synPresets = [
    'ta dobraja kniga',
    '*ta dobra kniga',
    '*iz domogo',
    'iz doma',
    'ta dobraja knizi jestje',
    '*dva doma jesut',
    'dobrjejszij brata',
  ];
  const cliticPresets = [
    { clause: 'V naczali sotvoril Bog njebo i zjemlju.', clitics: 'li by mi' },
    { clause: 'ta dobraja knizi jestje', clitics: 'li by mi' },
  ];
  const mtPresets = [
    { lang: 'ru', text: 'город и человек в доме' },
    { lang: 'uk', text: 'місто і людина в домі' },
    { lang: 'be', text: 'горад і чалавек у доме' },
  ];
  const mtMethodKey = {
    lexicon: 'footer.dict',
    morph_rule: 'ui.conf.DerivationRule',
    fallback: 'ui.conf.UnreconstructedFallback',
  };

  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('route.title.sintaksis'))}</span><span class="layer-tag">§9 · VASM</span></h1>
    <div class="article-sub">${esc(t('syntax.sub'))}</div>

    <h2 class="wiki-h2">${esc(t('syntax.heading'))}</h2>
    <div class="chips" id="sx-pre">${synPresets.map((s) => `<button type="button">${esc(s)}</button>`).join('')}</div>
    <div class="form-row">
      <input id="sx-in" type="text" value="${esc(param || synPresets[0])}" style="flex:1;min-width:220px" aria-label="${esc(t('syntax.input_aria'))}" />
      <button type="button" class="btn" id="sx-go">${esc(t('phon.check_btn'))}</button>
    </div>
    <div id="sx-out"></div>

    <h2 class="wiki-h2">${esc(t('syntax.input_aria'))}</h2>
    <div class="form-row">
      <button type="button" class="btn" id="sx-gen-go">${esc(t('route.special.random'))}</button>
      <span class="dim mono" id="sx-gen-seed"></span>
    </div>
    <div id="sx-gen-out"></div>

    <details class="wiki-box">
      <summary>${esc(t('morph.pron.clitic'))}</summary>
      <div class="box-body">
        <div class="chips" id="sx-cl-pre">${cliticPresets.map((p, i) => `<button type="button" data-idx="${i}">${esc(p.clitics)}</button>`).join('')}</div>
        <div class="form-row">
          <input id="sx-cl-clause" type="text" value="${esc(cliticPresets[0].clause)}" style="flex:1;min-width:180px" aria-label="${esc(t('syntax.input_aria'))}" />
          <input id="sx-cl-clitics" type="text" value="${esc(cliticPresets[0].clitics)}" style="min-width:120px" aria-label="${esc(t('morph.pron.clitic'))}" />
          <button type="button" class="btn" id="sx-cl-go">${esc(t('morph.build'))}</button>
        </div>
        <div id="sx-cl-out"></div>
      </div>
    </details>

    <details class="wiki-box">
      <summary>${esc(t('ui.lang.ru'))} · ${esc(t('ui.lang.uk'))} · ${esc(t('ui.lang.be'))} → ${esc(t('ui.lang.qru'))}</summary>
      <div class="box-body">
        <div class="chips" id="sx-mt-pre">${mtPresets.map((p, i) => `<button type="button" data-idx="${i}">${esc(p.text)}</button>`).join('')}</div>
        <div class="form-row">
          <select id="sx-mt-lang" aria-label="${esc(t('appendix.typo.col_lang'))}">
            <option value="ru">${esc(t('ui.lang.ru'))}</option>
            <option value="uk">${esc(t('ui.lang.uk'))}</option>
            <option value="be">${esc(t('ui.lang.be'))}</option>
          </select>
          <button type="button" class="btn" id="sx-mt-go">${esc(t('phon.derive_btn'))}</button>
        </div>
        <div class="form-row">
          <textarea id="sx-mt-in" rows="2" aria-label="${esc(t('phon.ortho_aria'))}">${esc(mtPresets[0].text)}</textarea>
        </div>
        <div id="sx-mt-out"></div>
      </div>
    </details>

    <details class="wiki-box" id="sx-ast-box">
      <summary>${esc(t('rail.grammar'))} · ${esc(t('rail.syntax'))} (AST)</summary>
      <div class="box-body">
        <div class="chips" id="sx-ast-pre"></div>
        <div class="form-row">
          <select id="sx-ast-reg" style="max-width:100%" aria-label="${esc(t('article.tab_law'))}">
            <option value="Plain">${esc(t('ui.layer.Layer1ProtoSlavic'))}</option>
            <option value="Liturgical">${esc(t('ui.layer.Layer1OcsDoublet'))}</option>
          </select>
          <select id="sx-ast-scr" style="max-width:100%" aria-label="${esc(t('appendix.typo.col_lang'))}">
            <option value="Latin">${esc(t('ui.lang.qru'))} (ASCII)</option>
            <option value="Cyrillic">${esc(t('ui.lang.cu'))}</option>
          </select>
          <select id="sx-ast-foot" aria-label="${esc(t('appendix.typo.col_stress'))}">
            <option value="">—</option>
            <option value="Iamb">˘ /</option>
            <option value="Trochee">/ ˘</option>
            <option value="Dactyl">/ ˘ ˘</option>
            <option value="Amphibrach">˘ / ˘</option>
            <option value="Anapest">˘ ˘ /</option>
          </select>
        </div>
        <div id="sx-ast-out"></div>
      </div>
    </details>

    <details class="wiki-box" id="sx-reader-box" open>
      <summary>${esc(t('rail.grammar'))} · ${esc(t('rail.bible_corpus'))} (AST)</summary>
      <div class="box-body">
        <div class="chips" id="sx-rd-works"></div>
        <div class="form-row">
          <select id="sx-rd-reg" style="max-width:100%" aria-label="${esc(t('article.tab_law'))}">
            <option value="Plain">${esc(t('ui.layer.Layer1ProtoSlavic'))}</option>
            <option value="Liturgical">${esc(t('ui.layer.Layer1OcsDoublet'))}</option>
          </select>
          <select id="sx-rd-scr" style="max-width:100%" aria-label="${esc(t('appendix.typo.col_lang'))}">
            <option value="Latin">${esc(t('ui.lang.qru'))} (ASCII)</option>
            <option value="Cyrillic">${esc(t('ui.lang.cu'))}</option>
          </select>
          <select id="sx-rd-foot" aria-label="${esc(t('appendix.typo.col_stress'))}">
            <option value="">—</option>
            <option value="Iamb">˘ /</option>
            <option value="Trochee">/ ˘</option>
            <option value="Dactyl">/ ˘ ˘</option>
            <option value="Amphibrach">˘ / ˘</option>
            <option value="Anapest">˘ ˘ /</option>
          </select>
          <select id="sx-rd-rhyme" aria-label="${esc(t('appendix.typo.col_stress'))}">
            <option value="None">—</option>
            <option value="Couplet">AABB</option>
            <option value="Alternate">ABAB</option>
            <option value="Enclosed">ABBA</option>
          </select>
        </div>
        <div id="sx-rd-out"></div>
      </div>
    </details>
  `;

  const sxIn = container.querySelector('#sx-in');
  const sxOut = container.querySelector('#sx-out');
  async function runSyntax() {
    const clean = sxIn.value.trim().replace(/^\*+/, '').trim();
    if (!clean) { sxOut.innerHTML = ''; return; }
    try {
      const res = await ctx.wasm.call('syntax_check', { sentence: clean });
      const issues = res.issues || [];
      const tokens = res.tokens || [];
      const bad = new Set(issues.map((it) => it.index));
      const msgs = issues.map((it) => ({
        word: tokens[it.index] || '',
        text: syntaxIssueText(it.code),
      }));
      const misspelt = tokens.filter((tk) => !validateRuthenianAscii(tk).valid);
      if (misspelt.length) {
        sxOut.innerHTML = `<div class="err-box">${t('syntax.misspelt', { words: misspelt.map((tk) => `<b>${esc(tk)}</b>`).join(', ') })}</div>`;
        return;
      }
      const fix = msgs.length
        ? await ctx.wasm.call('syntax_fix', { sentence: clean }).catch(() => null)
        : null;
      const fixHtml = fix?.changed ? `
        <div class="said-box">
          <div>→ ${wikilinkText(fix.fixed, esc)} <button type="button" class="mini-btn speak-btn" data-speak="${esc(fix.fixed)}" aria-pressed="false" aria-label="${esc(fix.fixed)}">♪</button> <button type="button" class="mini-btn" id="sx-apply" aria-label="${esc(t('phon.check_btn'))}">✓</button></div>
          ${fix.edits?.length ? `<div class="dim mono">${fix.edits.map((ed) => `${esc(ed.before)} → <b>${esc(ed.after)}</b>`).join(' · ')}</div>` : ''}
        </div>` : '';
      sxOut.innerHTML = `
        <p>${tokens.map((tk, i) => (bad.has(i)
          ? `<b class="copper">${esc(tk)}</b>`
          : `<a class="wikilink" href="${articleHash(tk)}">${esc(tk)}</a>`)).join(' ')}</p>
        <div class="${msgs.length ? 'err-box' : 'said-box'}">
          ${msgs.length
            ? msgs.map((m) => `<div>✗ <b>${esc(m.word)}</b>: ${esc(m.text)}</div>`).join('')
            : esc(t('syntax.ok'))}
        </div>
        ${fixHtml}`;
      const applyBtn = sxOut.querySelector('#sx-apply');
      if (applyBtn && fix?.fixed) {
        applyBtn.onclick = () => { sxIn.value = fix.fixed; runSyntax(); };
      }
    } catch {
      sxOut.innerHTML = `<div class="err-box">${esc(t('syntax.err'))}</div>`;
    }
  }
  container.querySelector('#sx-pre').onclick = (e) => {
    if (e.target.tagName === 'BUTTON') { sxIn.value = e.target.textContent; runSyntax(); }
  };
  container.querySelector('#sx-go').onclick = runSyntax;
  await runSyntax();

  let genSeed = 1;
  const genSeedEl = container.querySelector('#sx-gen-seed');
  const genOut = container.querySelector('#sx-gen-out');
  async function runGen() {
    try {
      const res = await ctx.wasm.call('generate_sentence', { seed: genSeed });
      const tokens = res.tokens || [];
      const morphemes = res.morphemes || [];
      const glosses = res.glosses || [];
      const sentence = tokens.join(' ');
      genSeedEl.textContent = `#${genSeed}`;
      genOut.innerHTML = `
        <div class="said-box">${tokens.map((tk) => `<a class="wikilink" href="${articleHash(tk)}">${esc(tk)}</a>`).join(' ')} <button type="button" class="mini-btn speak-btn" data-speak="${esc(sentence)}" aria-pressed="false" aria-label="${esc(sentence)}">♪</button></div>
        <div class="scroll-x"><table class="wikitable">
          <tbody>
            <tr><th>${esc(t('common.word'))}</th>${tokens.map((tk) => `<td><a class="wikilink" href="${articleHash(tk)}"><b>${esc(tk)}</b></a></td>`).join('')}</tr>
            <tr><th>${esc(t('morph.col_stem'))}</th>${morphemes.map((m) => `<td class="mono">${esc(m)}</td>`).join('')}</tr>
            <tr><th>${esc(t('common.meaning'))}</th>${glosses.map((g) => `<td class="dim mono">${esc(g)}</td>`).join('')}</tr>
          </tbody>
        </table></div>
        ${res.syntax_tree ? `<pre class="gram-code">${esc(res.syntax_tree)}</pre>` : ''}`;
    } catch {
      genOut.innerHTML = `<div class="err-box">${esc(t('syntax.err'))}</div>`;
    }
  }
  container.querySelector('#sx-gen-go').onclick = () => {
    genSeed += 1;
    runGen();
  };
  await runGen();

  const clClause = container.querySelector('#sx-cl-clause');
  const clClitics = container.querySelector('#sx-cl-clitics');
  const clOut = container.querySelector('#sx-cl-out');
  async function runClitic() {
    const clause = clClause.value.trim().split(/\s+/).filter(Boolean);
    const clitics = clClitics.value.trim().split(/\s+/).filter(Boolean);
    if (!clause.length && !clitics.length) { clOut.innerHTML = ''; return; }
    try {
      const res = await ctx.wasm.call('clitic_place', { clause, clitics });
      const placed = res.tokens || [];
      const pos = Number(res.position ?? -1);
      const clen = (res.cluster || []).length;
      const issues = res.issues || [];
      const line = placed.map((tk, i) => {
        const isCl = i >= pos && i < pos + clen;
        const label = isCl ? `<b class="gold">${esc(tk)}</b>` : esc(tk);
        return `<a class="wikilink" href="${articleHash(tk)}">${label}</a>`;
      }).join(' ');
      const placedText = placed.join(' ');
      clOut.innerHTML = `
        <div class="said-box">${line || '—'}${placedText ? ` <button type="button" class="mini-btn speak-btn" data-speak="${esc(placedText)}" aria-pressed="false" aria-label="${esc(placedText)}">♪</button>` : ''}</div>
        ${issues.length ? `<div class="err-box">${issues.map((it) => `<div>✗ <b>${esc(placed[it.index] || '')}</b>: ${esc(syntaxIssueText(it.code))}</div>`).join('')}</div>` : ''}`;
    } catch {
      clOut.innerHTML = `<div class="err-box">${esc(t('syntax.err'))}</div>`;
    }
  }
  container.querySelector('#sx-cl-pre').onclick = (e) => {
    const i = e.target.dataset?.idx;
    if (i !== undefined) {
      const p = cliticPresets[Number(i)];
      clClause.value = p.clause;
      clClitics.value = p.clitics;
      runClitic();
    }
  };
  container.querySelector('#sx-cl-go').onclick = runClitic;
  await runClitic();

  let mtLexiconPromise = null;
  const loadMtLexicon = () => {
    mtLexiconPromise ||= ctx.data.loadStation('mt_lexicon').catch(() => null);
    return mtLexiconPromise;
  };
  const mtLang = container.querySelector('#sx-mt-lang');
  const mtIn = container.querySelector('#sx-mt-in');
  const mtOut = container.querySelector('#sx-mt-out');
  async function runMt() {
    const lang = mtLang.value;
    const text = mtIn.value.trim();
    if (!text) { mtOut.innerHTML = ''; return; }
    try {
      let output = '';
      let tokens = [];
      if (lang === 'be') {
        const res = await ctx.wasm.call('ortho_convert', { script: 'be', direction: 'to_qru', text });
        output = res.output || '';
        const srcToks = text.split(/\s+/).filter(Boolean);
        const dstToks = output.split(/\s+/).filter(Boolean);
        tokens = srcToks.map((s, i) => ({ source: s, target: dstToks[i] || '', method: '' }));
      } else {
        const lexicon = await loadMtLexicon();
        const payload = lexicon ? { source_lang: lang, text, lexicon } : { source_lang: lang, text };
        const res = await ctx.wasm.call('mt_transduce', payload);
        output = res.output || '';
        tokens = res.tokens || [];
      }
      mtOut.innerHTML = `
        <div class="said-box">${wikilinkText(output, esc)}${output ? ` <button type="button" class="mini-btn speak-btn" data-speak="${esc(output)}" aria-pressed="false" aria-label="${esc(output)}">♪</button>` : ''}</div>
        ${tokens.length ? `<div class="scroll-x"><table class="wikitable">
          <thead><tr><th>${esc(t('appendix.col.col_source'))}</th><th>${esc(t('ui.lang.qru'))}</th><th>${esc(t('article.tab_law'))}</th></tr></thead>
          <tbody>${tokens.map((tk) => `
            <tr>
              <td class="mono">${esc(tk.source)}</td>
              <td>${wikilinkText(tk.target, esc)}</td>
              <td class="dim">${esc(t(mtMethodKey[tk.method] || 'ui.conf.UnreconstructedFallback'))}</td>
            </tr>`).join('')}
          </tbody>
        </table></div>` : ''}`;
    } catch {
      mtOut.innerHTML = `<div class="err-box">${esc(t('syntax.err'))}</div>`;
    }
  }
  container.querySelector('#sx-mt-pre').onclick = (e) => {
    const i = e.target.dataset?.idx;
    if (i !== undefined) {
      const p = mtPresets[Number(i)];
      mtLang.value = p.lang;
      mtIn.value = p.text;
      runMt();
    }
  };
  mtLang.onchange = runMt;
  container.querySelector('#sx-mt-go').onclick = runMt;
  await runMt();

  const astPre = container.querySelector('#sx-ast-pre');
  const astReg = container.querySelector('#sx-ast-reg');
  const astScr = container.querySelector('#sx-ast-scr');
  const astFoot = container.querySelector('#sx-ast-foot');
  const astOut = container.querySelector('#sx-ast-out');
  const astItems = await ctx.wasm.call('ast_showcase', {}).catch(() => []);
  let astIdx = 0;
  astPre.innerHTML = astItems.map((it, i) => `<button type="button" data-idx="${i}">${esc(it.title_qru)}</button>`).join('');
  async function runAst() {
    const item = astItems[astIdx];
    if (!item) { astOut.innerHTML = ''; return; }
    const register = astReg.value;
    const script = astScr.value;
    const foot = astFoot.value;
    try {
      let realized;
      let scansion = '';
      let meterHtml = '';
      let ok = true;
      if (foot) {
        const m = await ctx.wasm.call('optimize_meter', { clause: item.clause, foot, feet: 6, register, script });
        realized = m.best.realized;
        scansion = m.best.scansion;
        meterHtml = `<div class="scroll-x"><table class="wikitable">
          <thead><tr><th>#</th><th>${esc(t('appendix.typo.col_stress'))}</th><th>${esc(t('ui.lang.qru'))}</th></tr></thead>
          <tbody>${(m.candidates || []).slice(0, 4).map((c) => `
            <tr>
              <td class="mono">${c.cost}</td>
              <td class="mono gold">${esc(c.scansion)}</td>
              <td>${script === 'Cyrillic' ? esc(c.realized.surface) : wikilinkText(c.realized.latin, esc)}</td>
            </tr>`).join('')}
          </tbody>
        </table></div>`;
      } else {
        const r = await ctx.wasm.call('realize_ast', { clause: item.clause, register, script });
        realized = r.realized;
        scansion = r.scansion || '';
        ok = !(r.check?.issues?.length);
      }
      const lineHtml = script === 'Cyrillic'
        ? `<b>${esc(realized.surface)}</b> <span class="dim">(${wikilinkText(realized.latin, esc)})</span>`
        : wikilinkText(realized.latin, esc);
      const tokens = realized.tokens || [];
      const witnesses = item.witnesses || [];
      astOut.innerHTML = `
        <div class="said-box">
          <div>${lineHtml} <button type="button" class="mini-btn speak-btn" data-speak="${esc(realized.latin)}" aria-pressed="false" aria-label="${esc(realized.latin)}">♪</button> ${ok ? '<span class="gold">✓</span>' : ''}</div>
          ${scansion ? `<div class="dim mono" style="overflow-wrap:anywhere">${esc(scansion)}</div>` : ''}
        </div>
        ${meterHtml}
        <div class="scroll-x"><table class="wikitable">
          <thead><tr><th>${esc(t('common.word'))}</th><th>${esc(t('appendix.col.col_lemmas'))}</th><th>${esc(t('article.col_case'))}</th><th>${esc(t('morph.col_stem'))}</th></tr></thead>
          <tbody>${tokens.map((tk) => {
            const feats = [tk.pos, tk.case, tk.number, tk.gender, tk.person].filter(Boolean).map(fmtFeature).join(' · ');
            const syl = (tk.syllables || []).map((s, si) => (si === tk.stress_syllable && !tk.is_clitic ? `<b>${esc(s)}</b>` : esc(s))).join('·');
            return `<tr>
              <td><a class="wikilink" href="${articleHash(tk.surface)}"><b>${esc(tk.surface)}</b></a></td>
              <td><a class="wikilink" href="${articleHash(tk.lemma)}">${esc(tk.lemma)}</a></td>
              <td class="dim">${esc(feats)}</td>
              <td class="mono">${syl || '—'}</td>
            </tr>`;
          }).join('')}</tbody>
        </table></div>
        ${witnesses.length ? `<div class="said-box dim" style="overflow-wrap:anywhere">${witnesses.map((w) => `<code>${esc(w.ast_path)}</code> → <b>${esc(w.surface)}</b> (${esc([w.case, w.number].filter(Boolean).map(fmtFeature).join(' · '))})`).join(' · ')}</div>` : ''}`;
    } catch {
      astOut.innerHTML = `<div class="err-box">${esc(t('syntax.err'))}</div>`;
    }
  }
  astPre.onclick = (e) => {
    const i = e.target.dataset?.idx;
    if (i !== undefined) { astIdx = Number(i); runAst(); }
  };
  astReg.onchange = runAst;
  astScr.onchange = runAst;
  astFoot.onchange = runAst;
  await runAst();

  const rdWorks = container.querySelector('#sx-rd-works');
  const rdReg = container.querySelector('#sx-rd-reg');
  const rdScr = container.querySelector('#sx-rd-scr');
  const rdFoot = container.querySelector('#sx-rd-foot');
  const rdRhyme = container.querySelector('#sx-rd-rhyme');
  const rdOut = container.querySelector('#sx-rd-out');
  let rdIdx = 0;
  let rdRuleIdx = -1;
  let rdSel = null;

  async function runReader() {
    const register = rdReg.value;
    const script = rdScr.value;
    const foot = rdFoot.value;
    const rhyme = rdRhyme.value;
    try {
      const works = await ctx.wasm.call('ast_reader', { register, script });
      if (!Array.isArray(works) || !works.length) { rdOut.innerHTML = ''; return; }
      if (rdIdx >= works.length) rdIdx = 0;
      rdWorks.innerHTML = works.map((w, i) => `<button type="button" data-idx="${i}" data-on="${i === rdIdx ? 1 : 0}">${esc(w.title_qru)}</button>`).join('');
      const work = works[rdIdx];
      let verses = work.verses || [];
      let stanzaMeta = '';
      if (foot && verses.length) {
        const st = await ctx.wasm.call('optimize_stanza', {
          clauses: verses.map((v) => v.clause),
          foot,
          feet: 5,
          rhyme,
          register,
          script,
        });
        verses = (st.lines || []).map((ln, i) => ({
          ref_label: verses[i]?.ref_label || String(i + 1),
          clause: verses[i]?.clause,
          realized: ln.realized,
          scansion: ln.scansion,
        }));
        stanzaMeta = `<div class="dim mono">${esc(t('appendix.typo.col_stress'))}: ${st.total_cost}${st.total_rhyme_pairs ? ` · ${st.matched_rhyme_pairs}/${st.total_rhyme_pairs}` : ''}</div>`;
      }

      const rules = work.rules || [];
      if (rdRuleIdx >= rules.length) rdRuleIdx = -1;
      const activeRule = rdRuleIdx >= 0 ? rules[rdRuleIdx] : null;
      const hiSet = new Set((activeRule?.witnesses || []).map((w) => `${w.sentence}|${w.ast_path}`));

      function renderVerseTokens(v, vi) {
        const toks = v.realized?.tokens || [];
        const surfaceWords = (script === 'Cyrillic' ? v.realized.cyrillic : v.realized.latin).split(/\s+/);
        return toks.map((tk, ti) => {
          const shown = surfaceWords[ti] || tk.surface;
          const isHi = hiSet.has(`${v.realized.surface}|${tk.ast_path}`);
          const isSel = rdSel && rdSel.vi === vi && rdSel.ti === ti;
          return `<button type="button" class="mini-btn ast-tok" data-vi="${vi}" data-ti="${ti}" data-hi="${isHi ? 1 : 0}" data-sel="${isSel ? 1 : 0}">${esc(shown)}</button>`;
        }).join(' ');
      }

      const selVerse = rdSel && verses[rdSel.vi] ? verses[rdSel.vi] : verses[0];
      const selTok = rdSel && selVerse?.realized?.tokens?.[rdSel.ti]
        ? selVerse.realized.tokens[rdSel.ti]
        : selVerse?.realized?.tokens?.[0];

      const glossHtml = selTok ? (() => {
        const feats = [selTok.pos, selTok.case, selTok.number, selTok.gender, selTok.person].filter(Boolean).map(fmtFeature).join(' · ');
        const syl = (selTok.syllables || []).map((s, si) => (si === selTok.stress_syllable && !selTok.is_clitic ? `<b>${esc(s)}</b>` : esc(s))).join('·');
        return `<div class="said-box" id="sx-rd-gloss" style="overflow-wrap:anywhere">
          <div>
            <a class="wikilink" href="${articleHash(selTok.surface)}"><b>${esc(selTok.surface)}</b></a>
            → <a class="wikilink" href="${articleHash(selTok.lemma)}">${esc(selTok.lemma)}</a>
            <button type="button" class="mini-btn speak-btn" data-speak="${esc(selTok.surface)}" aria-pressed="false" aria-label="${esc(selTok.surface)}">♪</button>
          </div>
          <div class="dim">${esc(feats)}${selTok.role ? ` · <code>${esc(selTok.role)}</code>` : ''} · <code>${esc(selTok.ast_path)}</code>${syl ? ` · <span class="mono">${syl}</span>` : ''}</div>
        </div>`;
      })() : '';

      const rulesHtml = rules.length ? `
        <div class="chips" id="sx-rd-rules">${rules.map((r, ri) => `<button type="button" data-ridx="${ri}" data-on="${ri === rdRuleIdx ? 1 : 0}">${esc(r.title_qru)} (${r.witnesses.length})</button>`).join('')}</div>
        ${activeRule ? `<div class="said-box dim" style="overflow-wrap:anywhere">${activeRule.witnesses.map((w) => `<code>${esc(w.ast_path)}</code> → <b>${esc(w.surface)}</b>`).join(' · ')}</div>` : ''}
      ` : '';

      rdOut.innerHTML = `
        <div class="dim" style="margin:6px 0">${esc(work.subtitle_qru)}</div>
        ${stanzaMeta}
        <div class="said-box" style="display:flex;flex-direction:column;gap:8px">
          ${verses.map((v, vi) => `
            <div style="overflow-wrap:anywhere">
              <span class="mono dim">${esc(v.ref_label)}</span>
              ${renderVerseTokens(v, vi)}
              <button type="button" class="mini-btn speak-btn" data-speak="${esc(v.realized.latin)}" aria-pressed="false" aria-label="${esc(v.realized.latin)}">♪</button>
              ${foot ? `<div class="mono dim" style="font-size:0.85em">${esc(v.scansion)}</div>` : ''}
            </div>`).join('')}
        </div>
        ${glossHtml}
        ${rulesHtml}
      `;

      rdOut.querySelectorAll('.ast-tok').forEach((btn) => {
        btn.onclick = () => {
          rdSel = { vi: Number(btn.dataset.vi), ti: Number(btn.dataset.ti) };
          runReader();
        };
      });
      const rulesBox = rdOut.querySelector('#sx-rd-rules');
      if (rulesBox) {
        rulesBox.onclick = (e) => {
          const ri = e.target.dataset?.ridx;
          if (ri !== undefined) {
            const n = Number(ri);
            rdRuleIdx = rdRuleIdx === n ? -1 : n;
            runReader();
          }
        };
      }
    } catch {
      rdOut.innerHTML = `<div class="err-box">${esc(t('syntax.err'))}</div>`;
    }
  }
  rdWorks.onclick = (e) => {
    const i = e.target.dataset?.idx;
    if (i !== undefined) { rdIdx = Number(i); rdRuleIdx = -1; rdSel = null; runReader(); }
  };
  rdReg.onchange = runReader;
  rdScr.onchange = runReader;
  rdFoot.onchange = runReader;
  rdRhyme.onchange = runReader;
  await runReader();
}
