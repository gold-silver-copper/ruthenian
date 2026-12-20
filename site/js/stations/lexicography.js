import { paradigm } from './morphology.js';

function rank(entry) {
  const order = { noun: 0, verb: 1, adj: 2, adjective: 2 };
  return (entry.provenance.layer === 'Layer1ProtoSlavic' ? 0 : 4) + (order[entry.pos] ?? 3);
}

export async function render(container, ctx) {
  const { esc, t, fmtNum } = ctx;
  const meta = ctx.stationMeta('lexicography');
  const label = (key, fallback) => esc(t(key, fallback));
  const wordLink = word => `<button class="pill" data-open-word="${esc(word)}">${esc(word)}</button>`;
  const badge = (short, name) => `<span class="badge badge-layer${Number(short?.[1]) || 1}">${esc(name || short)}</span>`;
  container.innerHTML = `
    <header class="station-header"><h1>${meta.num} · ${esc(meta.title)}</h1>
      <p class="station-subtitle">${label('search_hint', 'Vvjeditje rusinskoje slovo.')}</p></header>
    <div class="lex-layout">
      <section class="card" style="min-width:0;overflow-wrap:anywhere">
        <div class="form-row">
          <input class="input" id="lex-search-input" autocomplete="off" placeholder="${label('search_placeholder', 'Poisk slova')}" value="${esc(ctx.param)}">
          <button class="btn btn-secondary" id="lex-search-clear" aria-label="Oczistitj">×</button>
        </div>
        <div id="lex-results-list" class="search-results-list" aria-live="polite"></div>
        <div id="lex-featured-wrap"><h3>${label('featured_entries', 'Izbrannyje statji')}</h3>
          <div class="pill-row" id="lex-featured-pills"></div></div>
      </section>
      <article id="lex-entry-pane" style="min-width:0;overflow-wrap:anywhere"></article>
    </div>`;
  const input = container.querySelector('#lex-search-input');
  const results = container.querySelector('#lex-results-list');
  const featured = container.querySelector('#lex-featured-pills');
  const pane = container.querySelector('#lex-entry-pane');
  const missing = label('no_results', 'Niczejgo nje najdjeno.');
  async function search() {
    const query = input.value.trim();
    results.replaceChildren();
    if (!query) return;
    try {
      const rows = await ctx.data.search(query, 40);
      if (input.value.trim() !== query) return;
      results.innerHTML = rows.map(r => `
        <button class="search-row ${r.w === ctx.param ? 'active' : ''}" data-open-word="${esc(r.w)}">
          <span class="search-row-top"><span class="search-row-headword">${esc(r.w)}</span>${badge(r.l)}</span>
          <span class="search-row-gloss">${esc(r.pq)} · ${esc(r.g)}</span>
        </button>`).join('') || missing;
    } catch {
      results.textContent = 'Oszibka poiska.';
    }
  }
  input.oninput = search;
  input.onkeydown = e => {
    if (e.key === 'Enter') ctx.openEntry(results.querySelector('button')?.dataset.openWord || input.value.trim());
    if (e.key === 'Escape') results.replaceChildren();
  };
  container.querySelector('#lex-search-clear').onclick = () => {
    input.value = '';
    results.replaceChildren();
    input.focus();
  };
  container.querySelector('.lex-layout').onclick = e => {
    const target = e.target.closest('[data-open-word]');
    if (target) ctx.openEntry(target.dataset.openWord);
  };

  async function show(entries, index) {
    const entry = entries[index];
    const { word, provenance: p, senses = [], synonyms = [], derived_words = [] } = entry;
    const sources = Object.entries(p.source_counts || {}).map(([lang, n]) => `${lang}: ${fmtNum(n)}`).join(' · ');
    const proof = [
      ['source_counts', 'Istoczniki', sources], ['etymon', 'Korenj', p.source_etymon],
      ['pie_root', 'Praindojevropjejskij korenj', p.pie_root], ['pbs_root', 'Prabaltoslavjanskij korenj', p.pbs_etymon],
      ['tier', 'Rang', p.tier_qru], ['confidence', 'Dostovjernostj', p.confidence_qru],
    ];
    pane.innerHTML = `
      <section class="card">
        ${entries.length > 1 ? `<div id="lex-pos-tabs" class="tabs">${entries.map((v, i) => `<button class="tab ${i === index ? 'tab-active' : ''}" data-index="${i}">${esc(v.pos_qru)} · ${esc(v.provenance.layer_short)}</button>`).join('')}</div>` : ''}
        <h2 class="entry-headword">${esc(word)}</h2>
        <div class="entry-meta-bar"><span class="badge">${esc(entry.pos_qru)}</span>${badge(p.layer_short, p.layer_qru)}</div>
        <p class="ipa">${esc(entry.ipa_broad)} · ${esc(entry.ipa_narrow)}</p>
        <p>${label('syllables', 'Slogi')}: <b>${esc(entry.syllables.join(' · '))}</b> · Prostoje Slovo: <b>${esc(entry.prost_slovo)}</b></p>
        <div class="pill-row"><button class="pill" id="lex-open-morph">Slovoizmjenjenije</button>
          <button class="pill" id="lex-open-phon">Fonjetika</button></div>
        <h3>${label('definitions', 'Znaczenija')}</h3>
        <ol class="sense-list">${senses.map(s => `<li>${esc(s.glosses.join('; '))}
          <div class="pill-row">${[...(s.tags || []), ...(s.source_langs || [])].map(tag => `<span class="tag">${esc(tag)}</span>`).join('')}</div></li>`).join('')}</ol>
      </section>
      <section class="card"><h2>${label('derivation_proof', 'Proishozzdjenije')}</h2>
        ${proof.filter(([, , value]) => value).map(([key, name, value]) => `<p>${label(key, name)}: <b>${esc(value)}</b></p>`).join('')}
        ${p.doublet_of ? `<p>${label('doublet_of', 'Dubljet slova')}: ${wordLink(p.doublet_of)}</p>` : ''}
        ${p.ocs_doublet ? `<p>${label('ocs_doublet', 'Staroslavjanskij dubljet')}: ${wordLink(p.ocs_doublet)}</p>` : ''}
        ${p.derivation_steps.map((step, i) => `<div class="trace-step"><span class="trace-step-num">${i + 1}</span>${esc(step)}</div>`).join('')}
      </section>
      ${synonyms.length ? `<section class="card"><h2>${label('synonyms', 'Sinonimy')}</h2><ol>${synonyms.map(s => `<li>${wordLink(s.word)} ${esc(s.pos_qru)} · ${esc(s.layer_qru)} · ${esc(s.tier_qru)} · ${esc(s.rank_score)}<p>${esc(s.shared_concept)}</p></li>`).join('')}</ol></section>` : ''}
      ${entry.word_family_root || derived_words.length ? `<section class="card"><h2>${label('word_family', 'Gnjezdo slov')}</h2>
        ${entry.word_family_root ? wordLink(entry.word_family_root) : ''}
        <div class="pill-row">${derived_words.map(wordLink).join('')}</div></section>` : ''}
      <section class="card"><h2>${label('paradigm', 'Paradigma')}</h2><div id="lex-paradigm-box"></div></section>`;
    pane.querySelector('#lex-pos-tabs')?.addEventListener('click', e => {
      if (e.target.matches('button')) show(entries, +e.target.dataset.index);
    });
    pane.querySelector('#lex-open-morph').onclick = () => ctx.navigate('morphology', word);
    pane.querySelector('#lex-open-phon').onclick = () => ctx.navigate('phonetics', word);
    const box = pane.querySelector('#lex-paradigm-box');
    try {
      box.innerHTML = await paradigm(ctx, entry.pos, word) || 'Paradigma njedostupna.';
    } catch {
      box.textContent = 'Nje udalosj postrojitj paradigmu.';
    }
  }
  search();
  const featuredRows = ctx.data.loadStation('featured_entries').then(rows => {
    featured.innerHTML = rows.map(r => wordLink(r.word)).join('');
    return rows;
  }).catch(() => {
    featured.textContent = 'Nje udalosj zagruzitj izbrannyje statji.';
    return [];
  });
  const lemma = ctx.param || (await featuredRows)[0]?.word || 'golova';
  try {
    const entries = await ctx.data.loadEntry(lemma);
    if (entries.length) await show(entries.sort((a, b) => rank(a) - rank(b)), 0);
    else {
      pane.innerHTML = `<section class="card"><p>${missing}</p><button class="btn btn-primary" id="lex-try-morph">Slovoizmjenjenije</button></section>`;
      pane.querySelector('button').onclick = () => ctx.navigate('morphology', lemma);
    }
  } catch {
    pane.textContent = 'Oszibka zagruzki statji.';
  }
}
