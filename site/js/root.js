// Slovnik — Osobnoje:Korjenj. One root seen at a chosen depth of time.
//
// A root is the set of words the rules of one stage connect. The compiler
// (`stations/roots.json`) says at which stage each sourced word still belongs;
// the generator (WASM) supplies every word the living rules can build. The
// tree shows one step and derives the next only when a word is opened.

import { articleHash } from './data.js';
import { specialHash, t } from './strings.js';

// From the present down. Choosing a stage also shows everything above it.
const STAGES = ['qru', 'sla-pro', 'ine-bsl-pro', 'ine-pro'];
const DEFAULT_DEPTH = 1;
const LOAN_LAYERS = ['S3', 'S4f', 'S4o'];

const posKey = (pos) => (pos === 'adjective' ? 'adj' : pos);
const enginePos = (pos) => (pos === 'adj' ? 'adjective' : pos);
const canDerive = (pos) => ['noun', 'verb', 'adjective'].includes(enginePos(pos));

const outcomeLists = (esc, fmtNum, grades) => ['hit', 'other_root', 'unsourced', 'gap'].map((o) => {
  const list = grades.filter((g) => g.outcome === o);
  return list.length ? `<details class="wiki-box"><summary>${esc(t(`root.outcome.${o}`))} (${fmtNum(list.length)})</summary>
    <ul class="box-body root-relatives">${list.map((g) => `<li><span class="mono">${esc(g.verb)} → <b>${esc(g.word)}</b></span> <span lang="en">${esc(g.gloss || '')}</span></li>`).join('')}</ul></details>` : '';
}).join('');

// Every root, filtered by its old form, its meaning or any word of its family.
// The exact word comes first; a root found only through its family names the word.
function renderRootList(container, { esc, fmtNum }, file, query = '') {
  container.innerHTML = `
    <h1 class="article-title"><span>${esc(t('route.special.korjenj'))}</span></h1>
    <div class="form-row"><input id="root-filter" type="text" style="flex:1;min-width:200px" value="${esc(query)}" placeholder="${esc(t('search.placeholder'))}" aria-label="${esc(t('search.placeholder'))}"></div>
    <p class="dim" id="root-found" aria-live="polite"></p>
    <ul class="root-relatives" id="root-list"></ul>
    <h2 class="wiki-h2">${esc(t('root.review'))} (${fmtNum(file.review.length)})</h2>
    <details class="wiki-box"><summary>${esc(t('root.rivals'))}</summary>
      <ul class="box-body root-relatives">${file.review.map((d) => `<li><b class="mono">${esc(d.word)}</b> <a class="wikilink" href="${specialHash('korjenj', d.root)}">${esc(d.root)}</a> <span class="mono dim">/ ${esc(d.reason)}</span>${d.quote ? ` <q lang="en">${esc(d.quote)}</q>` : ''}</li>`).join('')}</ul></details>
    <h2 class="wiki-h2">${esc(t('root.predicted'))} (${fmtNum(file.grades.length)})</h2>
    ${outcomeLists(esc, fmtNum, file.grades)}`;
  const input = container.querySelector('#root-filter');
  const plain = (text) => text.normalize('NFD').replace(/[\u0300-\u036f*]/g, '').toLowerCase();
  const rows = file.roots.map((r) => ({ r, text: plain([r.id, r.citation, r.word, r.gloss].join(' ')), family: r.family.map(plain) }));
  const draw = () => {
    const wanted = plain(input.value.trim());
    const matches = rows.map((row) => {
      const named = row.text.includes(wanted);
      const words = row.r.family.filter((_, i) => row.family[i].includes(wanted));
      const exact = plain(row.r.word) === wanted || row.family.includes(wanted);
      return { r: row.r, words: named ? [] : words, rank: exact ? 0 : named ? 1 : words.length ? 2 : 3 };
    });
    const found = matches.filter((m) => m.rank < 3).sort((a, b) => a.rank - b.rank);
    container.querySelector('#root-found').textContent = `${fmtNum(found.length)} / ${fmtNum(rows.length)}`;
    container.querySelector('#root-list').innerHTML = found.map(({ r, words }) => `<li>
      <a class="wikilink" href="${specialHash('korjenj', r.id)}">${esc(r.citation)}</a> <b>${esc(r.word)}</b>
      <span lang="en">${esc(r.gloss)}</span> <span class="dim">(${fmtNum(r.words)})</span>${r.doubts ? ' <b class="gold">?</b>' : ''}${words.length ? ` <span class="mono">← ${esc(words.join(', '))}</span>` : ''}</li>`).join('');
  };
  input.oninput = draw;
  draw();
}

export async function renderRootSpecial(container, ctx, param) {
  const { esc, fmtNum } = ctx;
  const file = await ctx.data.loadStation('roots');
  const line = file.roots.find((r) => r.id === param);
  if (!line) {
    renderRootList(container, ctx, file, param);
    return;
  }
  if (!ctx.wasm) {
    container.innerHTML = `<div class="err-box">${esc(t('wasm.err_uninit'))}</div>`;
    return;
  }
  const { root, review } = await ctx.data.loadStation(`roots/${line.file}`);
  const lang = (code) => {
    const label = t(`ui.lang.${code}`);
    return label.startsWith('ui.lang.') ? code : label;
  };
  const ruthenian = async (form) => (await ctx.wasm.call('derive_psl', { proto: form })) || {};
  // The entry that attests a word, as the dictionary spells it: persons are
  // capitalized (`Drug`). A borrowing or another part of speech with the same
  // spelling attests nothing (`stok` from English `-stock`).
  // So does one the dictionary derives from another root (`stajitj` from `tajitj`).
  // A generated word must come from its own line of bases: `prostatj` is from
  // `prost`, which joins this family only at the deepest stage, not `pro-` + `statj`.
  const rootKey = (word) => word.replace(/['-]+$/, '').toLowerCase();
  const family = new Set();
  const elsewhere = (e, row) => e.provenance.layer_short === 'S2' && e.word_family_root
    && !(row.line ? row.line.map(rootKey) : [...family]).includes(rootKey(e.word_family_root));
  const attesting = async (row) => {
    const { word } = row;
    for (const spelling of [word, word.charAt(0).toUpperCase() + word.slice(1)]) {
      const entries = await ctx.data.loadEntry(spelling).catch(() => []);
      const same = entries.filter((e) => posKey(e.pos) === posKey(row.pos)
        && !LOAN_LAYERS.includes(e.provenance.layer_short));
      const entry = same.find((e) => !elsewhere(e, row));
      if (entry) return entry;
      row.other ||= same[0]?.provenance.source_etymon;
    }
    return null;
  };
  const base = await ruthenian(root.citation);
  const verb = base.trace.output;
  family.add(rootKey(verb));
  for (const law of await Promise.all(root.members.map((m) => ruthenian(m.form)))) {
    if (law.trace?.output) family.add(rootKey(law.trace.output));
  }
  const isVerb = root.pos === 'verb';
  const grades = isVerb ? await ctx.wasm.call('grade_words', { stem: root.stem, yat: root.yat || null }) : [];

  // A sourced Proto-Slavic word, carried into Ruthenian by the sound laws.
  async function sourced(m) {
    const law = await ruthenian(m.form);
    const grade = m.link === 'grade' ? grades.find((g) => g.proto === m.word) : null;
    return {
      word: law.trace.output,
      pos: m.pos,
      proto: m.word,
      affixes: m.affixes || [],
      gloss: m.gloss,
      stage: m.stage,
      source: m.source,
      count: m.productivity,
      rivals: m.rivals || [],
      doubt: m.doubt,
      proto_steps: grade?.steps || [],
      steps: law.steps,
      id: m.id,
    };
  }
  const generated = (line) => (d) => ({
    line,
    word: d.word,
    pos: d.pos,
    affixes: [d.rule],
    gloss: d.gloss,
    stage: 'qru',
    base: d.source,
    rivals: [],
    proto_steps: [],
    steps: d.changes,
  });

  // One word per spelling: a source outranks the bare rule. Attested first.
  async function arrange(rows) {
    const seen = new Map();
    for (const row of rows) {
      const key = row.word.toLowerCase();
      if (!row.word || key === verb.toLowerCase()) continue;
      const known = seen.get(key);
      if (!known) seen.set(key, Object.assign(row, { since: row.stage }));
      // A word younger rules also build is there from their stage on.
      else if (STAGES.indexOf(row.stage) < STAGES.indexOf(known.since)) known.since = row.stage;
    }
    const out = [...seen.values()];
    const entries = await Promise.all(out.map(attesting));
    out.forEach((r, i) => {
      r.attested = entries[i] !== null;
      if (!r.attested) return;
      r.word = entries[i].word;
      // What the dictionary itself says of the origin, to check against ours.
      r.source ||= entries[i].provenance.source_etymon;
    });
    return out.sort((a, b) => STAGES.indexOf(a.since) - STAGES.indexOf(b.since)
      || Number(b.attested) - Number(a.attested) || a.word.localeCompare(b.word));
  }

  async function firstStep() {
    const members = root.members.filter((m) => m.base === root.id);
    const [own, noun, verbal] = await Promise.all([
      Promise.all(members.map(sourced)),
      isVerb ? ctx.wasm.call('derive_root', { root: verb, steps: 1 }) : [],
      ctx.wasm.call('derive_children', { word: verb, pos: enginePos(root.pos), path: isVerb ? ['-ti'] : [] }),
    ]);
    return arrange([...own, ...[...noun, ...verbal].map(generated([verb]))]);
  }
  async function nextStep(row, path) {
    const members = row.id ? root.members.filter((m) => m.base === row.id) : [];
    const [own, made] = await Promise.all([
      Promise.all(members.map(sourced)),
      canDerive(row.pos)
        ? ctx.wasm.call('derive_children', { word: row.word, pos: enginePos(row.pos), path }).catch(() => [])
        : [],
    ]);
    return arrange([...own, ...made.map(generated([...(row.line || [verb]), row.word]))]);
  }

  const stepLines = (steps) => (steps || []).map((s) => (
    `<li><span class="dim">${esc(s.law)}:</span> <span class="mono">${esc(s.before)} → <b class="gold">${esc(s.after)}</b></span></li>`)).join('');

  async function grammarLine(row) {
    if (enginePos(row.pos) !== 'noun') return '';
    const noun = await ctx.wasm.call('inflect_noun', { lemma: row.word }).catch(() => null);
    if (!noun) return '';
    return [ctx.ui?.genders?.[noun.gender] || noun.gender, noun.declension].filter(Boolean).join(' · ');
  }

  async function detail(row) {
    const from = row.proto ? root.members.find((m) => m.id === row.id)?.base : row.base;
    const grammar = await grammarLine(row);
    return `
      <ol class="root-steps">
        <li><span class="dim">${esc(from || '')}</span> ${row.affixes.map((a) => `<b class="mono">${esc(a)}</b>`).join(' ')}${row.count ? ` <span class="dim">(${fmtNum(row.count)})</span>` : ''}</li>
        ${stepLines(row.proto_steps)}
        ${row.proto ? `<li><span class="dim">${esc(lang(row.stage))}:</span> <b class="mono">${esc(row.proto)}</b></li>` : ''}
        ${stepLines(row.steps)}
        ${grammar ? `<li class="dim">${esc(grammar)}</li>` : ''}
        ${row.source ? `<li><span class="dim">${esc(t('root.source'))}:</span> <span class="mono">${esc(row.source)}</span></li>` : ''}
        ${row.other ? `<li><span class="dim">${esc(t('root.outcome.other_root'))}:</span> <span class="mono">${esc(row.other)}</span></li>` : ''}
        ${row.rivals.length ? `<li><span class="dim">${esc(t('root.rivals'))}:</span> <span class="mono">${esc(row.rivals.join(', '))}</span></li>` : ''}
        ${row.doubt ? `<li>? <q lang="en">${esc(row.doubt)}</q></li>` : ''}
      </ol>`;
  }

  // Rows live beside the DOM so an opened word can derive its own children.
  const rows = new Map();
  let nextId = 0;
  function treeHtml(list, path) {
    if (!list.length) return '';
    return `<ul class="root-tree">${list.map((row) => {
      const id = String(nextId += 1);
      rows.set(id, { row, path: [...path, ...row.affixes] });
      return `<li data-since="${row.since}">
        <button type="button" class="mini-btn" data-open="${id}" aria-expanded="false" aria-label="${esc(row.word)}">+</button>
        <span>${row.attested ? '' : '*'}<a class="wikilink" href="${articleHash(row.word)}">${esc(row.word)}</a>
        ${row.proto ? `<span class="mono dim">${esc(row.proto)}</span>` : `<span class="mono dim">${esc(row.affixes.join(' '))}</span>`}
        <span class="dim">${esc(ctx.posLabel(posKey(row.pos)))}</span>
        ${row.gloss ? `<span lang="en">${esc(row.gloss)}</span>` : ''}${row.doubt || row.rivals.length ? ' <b class="gold">?</b>' : ''}</span>
        <div data-body="${id}" hidden></div>
      </li>`;
    }).join('')}</ul>`;
  }

  // One inherited word per Slavic language: a list, not a box for each.
  const slavicRows = (list) => `<ul class="root-relatives">${list.map((r) => `
    <li><span class="dim">${esc(lang(r.lang))}:</span> <b lang="${esc(r.lang)}">${esc(r.word)}</b> <span class="mono dim">${esc([...r.via, r.source].join(' · '))}</span></li>`).join('')}</ul>`;
  const relativeRows = (list) => {
    const groups = new Map();
    for (const r of list) {
      if (!groups.has(r.lang)) groups.set(r.lang, []);
      groups.get(r.lang).push(r);
    }
    return [...groups].map(([code, words]) => `
      <details class="wiki-box"${words.length <= 12 ? ' open' : ''}><summary>${esc(lang(code))} (${fmtNum(words.length)})</summary>
        <ul class="box-body root-relatives">${words.map((r) => `
          <li><b lang="${esc(r.lang)}">${esc(r.word)}</b>${r.roman ? ` <i>${esc(r.roman)}</i>` : ''}
            ${r.gloss ? `<span lang="en">${esc(r.gloss)}</span>` : ''}
            <span class="mono dim">${esc([...r.via, r.source].join(' · '))}</span>
            ${r.rivals?.length ? `<span>? <span class="dim">${esc(t('root.rivals'))}:</span> <span class="mono">${esc(r.rivals.join(', '))}</span></span>` : ''}
            ${r.doubt ? `<span>? <q lang="en">${esc(r.doubt)}</q></span>` : ''}</li>`).join('')}
        </ul></details>`).join('');
  };

  const predicted = file.grades.filter((g) => g.verb === root.id);
  container.innerHTML = `
    <h1 class="article-title"><span>${esc(root.citation)}</span></h1>
    <div class="article-sub">${esc(verb)} · <span lang="en">${esc(root.gloss)}</span></div>
    <div class="chips"><a class="btn" href="${specialHash('korjenj')}">${esc(t('route.special.korjenj'))} (${fmtNum(file.roots.length)})</a></div>
    <h2 class="wiki-h2">${esc(t('root.depth'))}</h2>
    <div class="chips" id="root-depth">${STAGES.map((s, i) => `<button type="button" class="mini-btn" data-depth="${i}" aria-pressed="${i === DEFAULT_DEPTH}">${esc(lang(s))}</button>`).join('')}</div>
    <ul class="root-relatives" id="root-added" aria-live="polite"></ul>
    <h2 class="wiki-h2">${esc(t('root.origin'))}</h2>
    <ul class="root-relatives">
      <li><span class="dim">${esc(lang('sla-pro'))}:</span> <b class="mono">*${esc(root.stem)}-</b> <span class="mono dim">${esc(root.id)}</span></li>
      ${root.ancestors.map((a) => `<li><span class="dim">${esc(lang(a.stage))}:</span> <b class="mono">${esc(a.form)}</b> <span lang="en">${esc(a.gloss)}</span> <span class="mono dim">${esc(a.source)}</span></li>`).join('')}
    </ul>
    <h2 class="wiki-h2">${esc(t('root.words'))} <span class="dim" id="root-count"></span></h2>
    <p class="dim">* ${esc(t('morph.derive_possible'))}</p>
    <div id="root-tree"></div>
    <h2 class="wiki-h2">${esc(t('root.relatives'))}</h2>
    ${slavicRows(root.slavic)}
    ${relativeRows(root.relatives)}
    ${root.loans.length ? `<h2 class="wiki-h2">${esc(t('root.loans'))}</h2>${relativeRows(root.loans)}` : ''}
    ${review.length ? `<h2 class="wiki-h2">${esc(t('root.review'))} (${fmtNum(review.length)})</h2>
      <ul class="root-relatives">${review.map((d) => `<li><b class="mono">${esc(d.word)}</b> <span class="mono dim">${esc(d.reason)}</span>${d.quote ? ` <q lang="en">${esc(d.quote)}</q>` : ''}</li>`).join('')}</ul>` : ''}
    ${predicted.length ? `<h2 class="wiki-h2">${esc(t('root.predicted'))} (${fmtNum(predicted.length)})</h2>
      ${outcomeLists(esc, fmtNum, predicted)}` : ''}`;

  const tree = container.querySelector('#root-tree');
  const count = container.querySelector('#root-count');
  const depths = container.querySelector('#root-depth');
  const added = container.querySelector('#root-added');
  let depth = DEFAULT_DEPTH;
  // Every word is drawn once and stays in its place, opened or not: a stage
  // only uncovers its own words below those of the younger ones.
  function reveal() {
    tree.querySelectorAll('[data-since]').forEach((el) => {
      el.hidden = STAGES.indexOf(el.dataset.since) > depth;
    });
    count.textContent = `(${fmtNum(list.filter((row) => STAGES.indexOf(row.since) <= depth).length)})`;
    // The groups may lie below the screen: name their words beside the button.
    added.innerHTML = STAGES.slice(1, depth + 1).map((stage) => {
      const words = list.filter((row) => row.since === stage);
      return words.length ? `<li><span class="dim">+ ${esc(lang(stage))}:</span> ${words.map((row) => `${row.attested ? '' : '*'}<b>${esc(row.word)}</b>`).join(', ')}</li>` : '';
    }).join('');
    depths.querySelectorAll('[data-depth]').forEach((b) => b.setAttribute('aria-pressed', String(Number(b.dataset.depth) === depth)));
  }
  const list = await firstStep();
  if (!tree.isConnected) return;
  tree.innerHTML = STAGES.map((stage, i) => {
    const words = list.filter((row) => row.since === stage);
    const deeper = root.members.some((m) => m.stage === stage);
    const button = depths.querySelector(`[data-depth="${i}"]`);
    if (i > 0) button.textContent += ` +${fmtNum(words.length)}`;
    button.disabled = i > 0 && !words.length && !deeper;
    return words.length ? `<section data-since="${stage}"><h3 class="wiki-h3">${i > 0 ? '+ ' : ''}${esc(lang(stage))} (${fmtNum(words.length)})</h3>${treeHtml(words, [])}</section>` : '';
  }).join('');
  reveal();
  depths.onclick = (e) => {
    const button = e.target.closest('[data-depth]');
    if (!button) return;
    depth = Number(button.dataset.depth);
    reveal();
  };
  tree.onclick = async (e) => {
    const button = e.target.closest('[data-open]');
    if (!button) return;
    const body = tree.querySelector(`[data-body="${button.dataset.open}"]`);
    const open = button.getAttribute('aria-expanded') !== 'true';
    button.setAttribute('aria-expanded', String(open));
    button.textContent = open ? '−' : '+';
    body.hidden = !open;
    if (!open || body.dataset.ready) return;
    body.dataset.ready = 'true';
    const { row, path } = rows.get(button.dataset.open);
    const [info, children] = await Promise.all([detail(row), nextStep(row, path)]);
    if (!body.isConnected) return;
    body.innerHTML = info + treeHtml(children, path);
    reveal();
  };
}
