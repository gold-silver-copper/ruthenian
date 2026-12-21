// Search and inline inspection use the same document renderer. Only explicit
// navigation changes the URL; nested articles keep their own sense selection.
import { articleHash, articleLabel } from './data.js';
import { gramLabel, renderArticle, wikilinkText, WORD } from './article.js';
import { loadGrammar, renderDoc } from './grammar.js';
import { syntaxIssueText } from './special.js';
import { appendixHash, specialHash, t } from './strings.js';

function link(ctx, word, h) {
  return `<a class="wikilink" href="${articleHash(word, h)}">${ctx.esc(articleLabel(word, h))}</a>`;
}

async function readings(ctx, surface) {
  const analyses = await ctx.wasm.call('analyze_form', { surface }).catch(() => []);
  const candidates = new Set(analyses.map(r => r.lemma));
  // A dental or s can disappear in the infinitive. This is a candidate
  // generator only: replay the section's attested stem before accepting it.
  for (const stem of analyses.map(r => r.lemma)) {
    if (/[dst]$/.test(stem) && surface.startsWith(stem)) candidates.add(`${stem.slice(0,-1)}sti`);
  }
  candidates.delete(surface);
  const entries = (await Promise.all([...candidates].map(w => ctx.data.loadEntry(w)))).flat();
  const hits = await Promise.all(entries.map(async e => {
    const pos = e.pos === 'adj' ? 'adjective' : e.pos;
    const matches = analyses.filter(r => r.lemma === e.word && r.pos === pos);
    if (pos === 'verb' && e.hidden_stem) {
      const table = await ctx.wasm.call('inflect_verb', { lemma: e.word, hidden_stem: e.hidden_stem });
      matches.length = 0;
      matches.push(...[...table.non_past, ...table.l_participle, ...table.imperative].filter(c => c.form === surface));
    }
    if (!matches.length) return null;
    const features = matches.map(r => [r.case, r.person, r.number, r.gender].filter(Boolean).map(gramLabel).join(' '));
    return { ...e, features: [...new Set(features)].join(' · ') };
  }));
  return hits.filter(Boolean).sort((a,b) => Number(!!b.hidden_stem) - Number(!!a.hidden_stem) ||
    a.provenance.layer_short.localeCompare(b.provenance.layer_short) ||
    Number(!a.senses?.length) - Number(!b.senses?.length));
}

async function descendants(ctx, root, word, pos) {
  const [roots, family] = await Promise.all([
    ctx.data.loadStation('pie_roots').catch(() => []),
    ['noun', 'verb', 'adj', 'adjective'].includes(pos)
      ? ctx.wasm.call('generate_word_family', { root: word, pos: pos === 'adj' ? 'adjective' : pos }).catch(() => []) : [],
  ]);
  const words = new Set([word]);
  for (const row of roots) {
    if (row.pie_root === root || row.pbs_forms.includes(root)) {
      for (const child of row.ruthenian_descendants) words.add(child);
    }
  }
  const derived = family.slice(0, 12).map(d => `${link(ctx, d.word)} <span class="dim">${ctx.esc(d.rule)}</span>`);
  return `<p>${ctx.esc(t('appendix.cmp.col_descendants'))}: ${[...words].map(w => link(ctx, w)).join(' · ')}</p>` +
    (derived.length ? `<p>${ctx.esc(t('article.related_heading'))}: ${derived.join(' · ')}</p>` : '');
}

async function comparisons(ctx, word) {
  const { esc } = ctx;
  const [dial, roots] = await Promise.all(['dialectometry', 'pie_roots'].map(k => ctx.data.loadStation(k)));
  const rows = dial.sample_cognate_rows.filter(r => r.forms[dial.languages[0]] === word);
  const family = roots.filter(r => r.ruthenian_descendants.includes(word));
  return rows.map(r => `<p>${link(ctx, r.psl)}</p><div class="scroll-x"><table class="wikitable"><thead><tr>${Object.keys(r.forms).map(l => `<th>${esc(l)}</th>`).join('')}</tr></thead><tbody><tr>${Object.values(r.forms).map(w => `<td>${esc(w)}</td>`).join('')}</tr></tbody></table></div>`).join('') +
    family.map(r => `<details><summary>${esc(r.pie_root)}</summary>${r.ruthenian_descendants.map(w => link(ctx,w)).join(' · ')}</details>`).join('') +
    `<a href="${appendixHash('sravnjenije')}">${esc(t('route.appendix.sravnjenije'))}</a>`;
}

export async function renderQuery(host, ctx, raw, sub, h) {
  const { esc, wasm, data } = ctx;
  let word = raw.trim().replace(/[’ʼ]/g, "'");
  if (!word.startsWith('*') && /\p{Script=Cyrillic}/u.test(word)) {
    const script = /[ў]/i.test(word) ? 'be' : /[їєіґ]/i.test(word) ? 'uk' : 'ru';
    word = (await wasm.call('ortho_convert', { script, direction: 'to_qru', text: word })).output;
  }
  const pair = word.split(',').map(s => s.trim());
  if (pair.length === 2 && pair.every(s => s && !/\s/.test(s)) && !/[.!?]$/.test(word)) {
    if (!ctx.nested) ctx.setTabs?.([{ label: t('article.tab_article'), hash: articleHash(word), active: true }]);
    host.innerHTML = '<div class="comparison"><article></article><article></article></div>';
    await Promise.all([...host.querySelectorAll('article')].map((el,i) => renderQuery(el, {...ctx, nested:true}, pair[i])));
    return;
  }
  if (/\s/.test(word) && !(await data.loadEntry(word)).length) {
    if (!ctx.nested) {
      ctx.setTabs?.([
        { label: t('article.tab_article'), hash: articleHash(word), active: true },
        { label: t('rail.syntax'), hash: specialHash('sintaksis', word), active: false },
      ]);
    }
    const { tokens, issues } = await wasm.call('syntax_check', { sentence: word });
    host.innerHTML = `<h1 class="article-title"><span>${tokens.map(w => link(ctx,w)).join(' ')}</span></h1>
      <div class="${issues.length ? 'err-box' : 'said-box'}">${issues.length ? issues.map(i => `<div>✗ <b>${esc(tokens[i.index])}</b>: ${esc(syntaxIssueText(i.code))}</div>`).join('') : esc(t('syntax.ok'))}</div>
      <p><a class="btn" href="${specialHash('sintaksis',word)}">${esc(t('rail.syntax'))}</a></p>`;
    return;
  }
  let intro = '';
  if (word.startsWith('*')) {
    const d = await wasm.call('derive_psl', { proto: word });
    intro = `<details class="wiki-box" open><summary>${esc(word)} → ${esc(d.trace.output)}</summary><div class="box-body">` +
      `<p>${esc(word)} → ${link(ctx,d.trace.output)}${d.doublet?.learned ? ` · ${esc(t('phon.doublet_lbl'))} ${link(ctx,d.doublet.learned)}` : ''}</p>` +
      `<ol class="def-list">${d.steps.map(s => `<li><button type="button" data-law="${esc(s.law)}">${esc(s.law)}: ${esc(s.before)} → ${esc(s.after)}</button></li>`).join('')}</ol></div></details>`;
    word = d.trace.output;
  } else if (!h) {
    const exact = await data.loadEntry(word);
    const hits = await readings(ctx, word).catch(() => []);
    if (hits.length) {
      const alternatives = hits.map(e => `<p>${link(ctx, e.word, e.h)} · ${esc(e.features)}</p>`).join('');
      intro = `<details class="wiki-box"><summary>${esc(t('morph.analyze_heading'))} · ${esc(word)} (${hits.length})</summary><div class="box-body">${alternatives}</div></details>`;
      if (!exact.length) {
        ctx = { ...ctx, surface: word };
        word = hits[0].word;
        h = hits[0].h;
      }
    }
  }
  await renderArticle(host, ctx, word, sub, h);
  if (intro) host.insertAdjacentHTML('afterbegin', intro);
  for (const box of host.querySelectorAll('[data-corpus], [data-compare]')) {
    box.addEventListener('toggle', async () => {
      const html = box.dataset.compare ? comparisons(ctx, box.dataset.compare) : examples(ctx, box.dataset.corpus);
      box.insertAdjacentHTML('beforeend', `<div class="box-body">${await html.catch(() => esc(t('err.load_prefix')))}</div>`);
    }, { once: true });
  }
}

async function examples(ctx, form) {
  const target = String(form || '').toLowerCase();
  const hits = new Map();
  function add(text, reference = '') {
    if (!text || hits.size >= 6) return;
    const key = text.trim().toLowerCase();
    if (hits.has(key) || !key.match(WORD)?.includes(target)) return;
    const label = reference ? `<span class="dim">${ctx.esc(reference)}</span> ` : '';
    hits.set(key, `<p>${label}${wikilinkText(text, ctx.esc, target)} <button type="button" class="mini-btn speak-btn" data-speak="${ctx.esc(text)}" aria-pressed="false" aria-label="${ctx.esc(text)}">♪</button></p>`);
  }
  const indexed = (await ctx.data.loadCorpusMatches?.(target).catch(() => [])) || [];
  for (const pair of indexed) {
    if (Array.isArray(pair)) add(pair[1], pair[0]);
  }
  if (hits.size < 6) {
    const [parallel, corpus] = await Promise.all(['bible_parallel', 'corpus_stats'].map(k => ctx.data.loadStation(k).catch(() => null)));
    for (const passage of parallel?.passages || []) {
      for (const v of passage.verses) {
        const reference = `${passage.reference} · ${t('appendix.bible.col_verse')} ${v.verse}`;
        add(v.ruthenian_from_ru, reference);
        add(v.ruthenian_from_uk, reference);
      }
    }
    for (const text of corpus?.kwic_corpus_verses || []) {
      if (hits.size >= 6) break;
      add(text);
    }
  }
  return hits.size ? [...hits.values()].join('') : `<p class="dim">${ctx.esc(t('appendix.bible.kwic_empty'))}</p>`;
}

async function explain(ctx, button) {
  const { esc } = ctx;
  const { law, cell, category, features } = button.dataset;
  const section = button.closest('[data-word]');
  if (button.dataset.root) return descendants(ctx, button.dataset.root, section.dataset.word, section.dataset.pos);
  const grammar = await loadGrammar();
  function rule(file, name) {
    const mod = grammar.find(m => m.file === `${file}.rs`);
    const entry = mod?.entries.findLast(e => e.name === name);
    if (!entry) return '';
    return `<div class="gram-doc">${renderDoc(entry.doc, esc)}<a href="${appendixHash('grammatika',`${mod.krate}/${file}`)}">${esc(t('rail.grammar'))} · ${esc(name)}</a></div>`;
  }
  if (law) {
    const words = await ctx.data.loadStation('featured_entries');
    const related = words.filter(e => e.provenance.derivation_steps?.some(s => s.startsWith(`${law}:`)));
    const laws = grammar.find(m => m.file === 'psl.rs').entries.find(e => e.name === 'PSL_LAWS');
    const lines = laws.doc.split('\n');
    const index = lines.findIndex(l => l.includes(law));
    const end = lines.findIndex((l,i) => i > index && !l.trim());
    return `<b>${esc(law)}</b><p>${related.map(e => link(ctx,e.word)).join(' · ')}</p>` +
      (index < 0 ? '' : renderDoc(lines.slice(index,end < 0 ? undefined : end).join('\n'),esc)) + rule('psl','derive_psl');
  }
  if (category) return rule('grammar',category) || esc(gramLabel(category));
  const pos = section?.dataset.pos;
  const stem = button.querySelector('span') ? button.firstChild.textContent : '';
  const parts = stem && stem !== cell ? `${esc(stem)} + ${esc(cell.slice(stem.length))} → ` : '';
  const grid = button.closest('table');
  const heading = grid.closest('.scroll-x').previousElementSibling?.textContent;
  const verbRule = heading === t('article.verb_past') ? 'l_participle' : heading === t('article.verb_imperative') ? 'imperative' : 'NON_PAST';
  const doc = pos === 'verb' ? rule('verb',verbRule) : pos === 'adj' ? rule('adjective','LONG_ADJECTIVE') : pos === 'noun' ? rule('noun',grid.dataset.rule || 'ending') : '';
  return `<p>${parts}<b>${esc(cell)}</b> · ${features.split(' ').map(gramLabel).map(esc).join(' · ')}</p>${doc}${await examples(ctx,cell)}`;
}

// Keep real links for copying, opening another tab and navigating without JS interception.
export async function inspectClick(event, ctx) {
  const skipBtn = event.target.closest('button[data-skip]');
  if (skipBtn) {
    const bar = skipBtn.closest('.ablate-bar');
    if (!bar) return;
    const on = skipBtn.getAttribute('aria-pressed') !== 'true';
    skipBtn.setAttribute('aria-pressed', String(on));
    skipBtn.textContent = `${on ? '✗' : '✓'} ${skipBtn.dataset.skip}`;
    const skip = [...bar.querySelectorAll('button[data-skip][aria-pressed="true"]')].map(b => b.dataset.skip);
    const out = bar.querySelector('.ablate-out');
    if (!skip.length) { out.hidden = true; out.innerHTML = ''; return; }
    try {
      const res = await ctx.wasm.call('derive_psl_ablate', { proto: bar.dataset.ablate, skip });
      const word = res.trace?.output || '—';
      const trail = (res.steps || []).map(s => `${s.before} → ${s.after}`).join(' · ');
      out.innerHTML = `<div class="said-box">${ctx.esc(bar.dataset.ablate)} → <b class="gold">${ctx.esc(word)}</b> <button type="button" class="mini-btn speak-btn" data-speak="${ctx.esc(word)}" aria-pressed="false" aria-label="${ctx.esc(word)}">♪</button>${trail ? ` <span class="dim mono">(${ctx.esc(trail)})</span>` : ''}</div>`;
      out.hidden = false;
    } catch {
      out.innerHTML = `<div class="err-box">${ctx.esc(t('phon.psl_err'))}</div>`;
      out.hidden = false;
    }
    return;
  }
  if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
  const control = event.target.closest('a.wikilink, [data-cell], [data-law], [data-category], [data-root]');
  if (!control || (control.hash && !control.hash.startsWith(articleHash('')))) return;
  if (control.matches('.wikilink') && control.closest('.portal-box, .wiki-toc, .catlinks, .wikitable:not(.paradigm)')) return;
  event.preventDefault();
  const anchor = control.closest('.scroll-x, li, p, h1') || control;
  const previous = anchor.nextElementSibling;
  if (previous?.matches('.inspection')) {
    const same = previous.source === control;
    previous.source.setAttribute('aria-expanded','false');
    previous.remove();
    if (same) return;
  }
  const panel = document.createElement('aside');
  panel.className = 'inspection';
  panel.source = control;
  control.setAttribute('aria-expanded','true');
  panel.innerHTML = `<button type="button">×</button><div>${ctx.esc(t('rail.loading'))}</div>`;
  panel.firstChild.onclick = () => { panel.remove(); control.setAttribute('aria-expanded','false'); control.focus(); };
  anchor.after(panel);
  panel.firstChild.focus({ preventScroll: true });
  const body = panel.lastChild;
  try {
    if (control.hash) {
      const [, , name, sub, h] = control.hash.split('/');
      await renderQuery(body, { ...ctx, nested: true }, decodeURIComponent(name), sub, Number(h) || null);
      body.insertAdjacentHTML('afterbegin', `<a href="${ctx.esc(control.hash)}">${ctx.esc(t('home.read_full'))} ↗</a>`);
    } else body.innerHTML = await explain(ctx,control);
  } catch (err) { body.textContent = err.message; }
  if (panel.isConnected && document.activeElement === panel.firstChild) panel.scrollIntoView({ block: 'nearest' });
}
