// A continuous article, with one section per dictionary identity.
import { renderEtymTreeSvg, sisterForms } from './atlas.js';
import { articleHash, articleLabel } from './data.js';
import { coreMark, loadLangNames, originHtml } from './etymon.js';
import { libraryHtml, libraryWords } from './library.js';
import { ROUTES, specialHash, t } from './strings.js';

const CASES = ['Nominative', 'Vocative', 'Accusative', 'Genitive', 'Ablative', 'Dative', 'Instrumental', 'Locative'];
const NUMBERS = ['Singular', 'Dual', 'Plural'];
const GENDERS = ['Masculine', 'Feminine', 'Neuter'];
const PERSONS = ['First', 'Second', 'Third'];

const GRAM_KEY = {
  Nominative: 'gram.case.Nominative',
  Vocative: 'gram.case.Vocative',
  Accusative: 'gram.case.Accusative',
  Genitive: 'gram.case.Genitive',
  Ablative: 'gram.case.Ablative',
  Dative: 'gram.case.Dative',
  Instrumental: 'gram.case.Instrumental',
  Locative: 'gram.case.Locative',
  Singular: 'gram.number.Singular',
  Dual: 'gram.number.Dual',
  Plural: 'gram.number.Plural',
  Masculine: 'gram.gender.Masculine',
  Feminine: 'gram.gender.Feminine',
  Neuter: 'gram.gender.Neuter',
  First: 'gram.person.First',
  Second: 'gram.person.Second',
  Third: 'gram.person.Third',
  Animate: 'gram.anim.Animate',
  Inanimate: 'gram.anim.Inanimate',
};

// Inherited layers first; 6 and above are English words respelled.
export const LAYER_RANK = { S1: 1, S1a: 2, S2: 3, S2m: 4, S3: 5, S5v: 5, S5o: 5, S4f: 6, S4o: 7 };

const POS_GRAM = new Set(['Noun', 'Verb', 'Adjective', 'Adverb', 'Pronoun', 'Preposition', 'Conjunction', 'Numeral', 'Particle']);
const ABBR_GRAM = new Set([...CASES, ...NUMBERS, ...GENDERS, 'Animate', 'Inanimate', 'Definite', 'Indefinite']);

export function gramLabel(k, abbr = false) {
  if (!k) return '';
  const s = String(k);
  const cap = s.charAt(0).toUpperCase() + s.slice(1).toLowerCase();
  const key = GRAM_KEY[s] || GRAM_KEY[cap];
  if (abbr) {
    if (POS_GRAM.has(cap)) return t(`gram.pos.${cap}`);
    if (ABBR_GRAM.has(cap)) return t(`gram.abbr.${cap}`);
  }
  return key ? t(key) : s;
}

export function layerBadgeClass(layer) {
  if (layer === 'Layer1OcsDoublet' || layer === 'S1a') return 'l-ocs';
  if (String(layer).includes('Layer2') || String(layer).startsWith('S2')) return 'l-l2';
  if (String(layer).includes('Layer3') || layer === 'S3') return 'l-l3';
  if (String(layer).includes('Layer4') || String(layer).startsWith('S4')) return 'l-l4';
  if (String(layer).includes('Layer5') || String(layer).startsWith('S5')) return 'l-l5';
  return 'l-l1';
}

export const WORD = /([A-Za-z][A-Za-z']*)/g;

export function wikilinkText(text, esc, highlight = '') {
  if (!text) return '';
  return String(text).split(WORD).map((tok, i) => {
    if (i % 2 === 0) return esc(tok);
    const label = highlight && tok.toLowerCase() === highlight ? `<b class="gold">${esc(tok)}</b>` : esc(tok);
    return `<a class="wikilink" href="${articleHash(tok)}">${label}</a>`;
  }).join('');
}

export function renderAblationStrip(proto, steps, esc, op = 'derive_psl_ablate') {
  const laws = [...new Set((steps || [])
    .filter(s => s.law && !s.rule?.startsWith('render_') && !s.rule?.startsWith('clean_'))
    .map(s => s.law))];
  if (!proto || !laws.length) return '';
  return `<div class="ablate-bar" data-ablate="${esc(proto)}" data-op="${op}">
    <div class="chips">${laws.map(law => `<button type="button" data-skip="${esc(law)}" aria-pressed="false">✓ ${esc(law)}</button>`).join('')}</div>
    <div class="ablate-out dim" hidden></div>
  </div>`;
}

async function reflexes(ctx, proto, word, attested, adjective) {
  const { esc } = ctx;
  const d = await ctx.wasm.call(adjective ? 'derive_adjective' : 'derive_psl', { proto }).catch(() => null);
  if (!d) return { html: '', data: null };
  const link = w => `<a class="wikilink" href="${articleHash(w)}">${esc(w)}</a>`;
  const rows = [
    [t('ui.lang.sla-pro'), link(proto)],
    [t('ui.lang.qru'), `<b>${esc(word)}</b>`],
    ...sisterForms(attested, d).map(([lang, form]) => [t(`ui.lang.${lang}`), esc(form)]),
  ];
  if (d.doublet?.learned) rows.push([t('phon.doublet_lbl'), link(d.doublet.learned)]);
  const html = `<div class="scroll-x"><table class="wikitable">
    <tbody>${rows.map(([label, value]) => `<tr><th scope="row">${esc(label)}</th><td>${value}</td></tr>`).join('')}</tbody>
  </table></div>${renderAblationStrip(proto, d.steps, esc, adjective ? 'derive_adjective' : undefined)}`;
  return { html, data: d };
}

export function renderParadigmGrid(ctx, cells, rows = CASES, rowKey = 'case', cols = NUMBERS, colKey = 'number', flash = false) {
  const { esc } = ctx;
  const lbl = (k) => ctx.ui?.cases?.[k] || ctx.ui?.numbers?.[k] || ctx.ui?.genders?.[k] || gramLabel(k);
  const head = rowKey === 'case' ? t('article.col_case') : rowKey === 'gender' ? t('article.col_gender') : t('article.col_person');
  const category = (key) => {
    const label = esc(lbl(key));
    const short = PERSONS.includes(key) ? label : esc(t(`gram.abbr.${key}`));
    return `<button type="button" data-category="${esc(key)}" aria-label="${label}"><span>${label}</span><span>${short}</span></button>`;
  };
  return `<div class="scroll-x"><table class="wikitable paradigm" data-rule="${esc(ctx.rule || '')}">
    <thead><tr><th>${esc(head)}</th>${cols.map((c) => `<th>${category(c)}</th>`).join('')}</tr></thead>
    <tbody>${rows.map((r) => `
      <tr class="${r === 'Vocative' || r === 'Ablative' ? 'row-accent' : ''}">
        <th>${category(r)}</th>
        ${cols.map((c) => {
          const hit = cells.find((x) => x[rowKey] === r && x[colKey] === c);
          const form = hit?.form;
          if (!form) return '<td>—</td>';
          const stem = ctx.stem && form.startsWith(ctx.stem) ? ctx.stem : '';
          const label = stem ? `${esc(stem)}<span>${esc(form.slice(stem.length))}</span>` : esc(form);
          return `<td class="${flash ? 'struck' : ''}"><button type="button" data-cell="${esc(form)}" data-features="${esc([r,c].join(' '))}" ${ctx.surface === form ? 'data-match' : ''}>${label}</button></td>`;
        }).join('')}
      </tr>`).join('')}
    </tbody>
  </table></div>`;
}

export async function buildLiveParadigmHtml(ctx, pos, lemma, opts = {}) {
  const { esc } = ctx;
  const p = pos === 'adjective' ? 'adj' : pos;
  if (!['noun', 'adj', 'verb', 'pronoun', 'numeral'].includes(p)) return '';
  try {
    const payload = p === 'pronoun' ? opts : p === 'numeral' ? { value: Number(lemma) } : { lemma };
    const d = opts.table || await ctx.wasm.call(`inflect_${p}`, payload);
    const rule = d.declension === 'II' ? (d.gender === 'Neuter' ? 'II_NEUTER' : 'II_MASCULINE') : d.declension;
    ctx = { ...ctx, stem: d.stem, rule };
    const anim = opts.animacy || 'Inanimate';
    const flash = Boolean(opts.flash);

    if (p === 'noun') {
      return `<p class="dim">${esc(t('article.noun_meta', { gender: gramLabel(d.gender), animacy: gramLabel(d.animacy), declension: d.declension }))} <code>${esc(d.stem)}</code></p>` +
        renderParadigmGrid(ctx, d.paradigm, CASES, 'case', NUMBERS, 'number', flash);
    }
    if (p === 'adj') {
      const style = opts.style || 'long';
      const subset = (d[style] || []).filter((c) => c.animacy === anim);
      return `<p class="dim">${esc(style === 'long' ? t('morph.style_long') : t('morph.style_short'))} · ${esc(gramLabel(anim))} · ${esc(t('article.adj_meta_comp'))} <code>${esc(d.comparative)}</code> · ${esc(t('article.adj_meta_sup'))} <code>${esc(d.superlative)}</code></p>` +
        GENDERS.map((g) => `<h4 class="wiki-h3">${esc(gramLabel(g))}</h4>${renderParadigmGrid(ctx, subset.filter((c) => c.gender === g), CASES, 'case', NUMBERS, 'number', flash)}`).join('');
    }
    if (p === 'verb') {
      const ex = d.examples || {};
      const pt = d.participles || {};
      return `<h4 class="wiki-h3">${esc(t('article.verb_non_past'))}</h4>` +
        renderParadigmGrid(ctx, d.non_past, PERSONS, 'person', NUMBERS, 'number', flash) +
        `<h4 class="wiki-h3">${esc(t('article.verb_past'))}</h4>` +
        renderParadigmGrid(ctx, d.l_participle, GENDERS, 'gender', NUMBERS, 'number', flash) +
        `<h4 class="wiki-h3">${esc(t('article.verb_imperative'))}</h4>` +
        renderParadigmGrid(ctx, d.imperative.filter((c) => c.person === 'Second' || (c.person === 'First' && c.number !== 'Singular')), PERSONS.slice(0, 2), 'person', NUMBERS, 'number', flash) +
        `<div class="meta-strip"><span>${esc(t('article.verb_perf'))} <code>${esc(ex.perfect || '—')}</code></span><span>${esc(t('article.verb_plup'))} <code>${esc(ex.pluperfect || '—')}</code></span><span>${esc(t('article.verb_fut'))} <code>${esc(ex.future || '—')}</code></span><span>${esc(t('article.verb_cond'))} <code>${esc(ex.conditional || '—')}</code></span><span>${esc(t('article.verb_part'))} <code>${esc(pt.present_active || '—')}</code> / <code>${esc(pt.past_passive || '—')}</code></span></div>`;
    }
    if (p === 'numeral') {
      return `<p class="dim">${esc(t('article.num_card'))} <code>${esc(d.cardinal)}</code> · ${esc(t('article.num_ord'))} <code>${esc(d.ordinal)}</code></p>` +
        renderParadigmGrid(ctx, d.paradigm.filter((c) => c.animacy === anim), CASES, 'case', GENDERS, 'gender', flash);
    }
    const norm = d.paradigm.map((c) => ({ ...c, number: d.number })).filter((c) => !c.animacy || c.animacy === anim);
    return renderParadigmGrid(ctx, norm, CASES, 'case', [d.number], 'number', flash);
  } catch {
    return '';
  }
}

export async function renderArticle(container, ctx, rawWord, subTab = ROUTES.sub.statja, h = null) {
  const { esc, fmtNum } = ctx;
  const word = String(rawWord || t('example.golova')).trim();

  if (!ctx.nested) {
    ctx.setTabs?.([
      { label: t('article.tab_article'), hash: articleHash(word, h), active: subTab === ROUTES.sub.statja },
      { label: t('article.tab_paradigm'), hash: articleHash(word, h, ROUTES.sub.paradigma), active: subTab === ROUTES.sub.paradigma },
      { label: t('article.tab_law'), hash: articleHash(word, h, ROUTES.sub.zakon), active: subTab === ROUTES.sub.zakon },
    ]);
  }

  // The compiler assigns the same section numbers in all three indexes.
  const other = word.replace(/^[A-Za-z]/, (c) => (c === c.toLowerCase() ? c.toUpperCase() : c.toLowerCase()));
  const [entries, alternate] = await Promise.all([
    ctx.data.loadEntry(word),
    other !== word ? ctx.data.loadEntry(other) : [],
    loadLangNames(ctx),
  ]);
  const seeAlso = alternate.length ? `<p>${esc(t('article.see_also'))} <a class="wikilink" href="${articleHash(other)}">${esc(other)}</a>.</p>` : '';
  // Keep compiler section numbers stable even when a low-evidence loan
  // sorts after a defined inherited reading or a deep link selects a sense.
  entries.sort((a, b) => Number(b.h === h) - Number(a.h === h) ||
    Number(!a.senses?.length) - Number(!b.senses?.length) || (a.h || 1) - (b.h || 1));

  if (!entries.length) {
    // An inherited adjective is entered in its short form (`dobr`, not `dobryj`).
    const short = /[^aeiouy](yj|ij)$/.test(word) ? word.replace(/(yj|ij)$/, '') : '';
    if (short && (await ctx.data.loadEntry(short)).some((e) => e.pos === 'adj')) {
      return renderArticle(container, { ...ctx, surface: word }, short, subTab, h);
    }
    const near = await ctx.data.search(word, 12);
    const liveHtml = await buildLiveParadigmHtml(ctx, /(tj'?|[^aeiouy]ti|czj)$/.test(word) ? 'verb' : /[yi]j$/.test(word) ? 'adj' : 'noun', word);
    container.innerHTML = `
      <h1 class="article-title"><span>${esc(word)}</span><span class="layer-tag l-l5">${esc(t('article.not_in_dict_tag'))}</span></h1>
      <div class="article-sub">${esc(t('article.from_slovnik'))}</div>
      ${seeAlso}
      <p>${t('article.not_in_dict_msg', { word: `<strong>${esc(word)}</strong>` })} ${liveHtml ? esc(t('article.live_below')) : ''}</p>
      ${liveHtml ? `<details class="wiki-box" open><summary>${esc(t('article.live_paradigm'))}</summary><div class="box-body">${liveHtml}</div></details>` : ''}
      ${near.length ? `
        <h2 class="wiki-h2">${esc(t('article.nearby_heading'))}</h2>
        <div class="chips">${near.map((r) => `<a class="btn" href="${articleHash(r.w, r.h)}">${esc(articleLabel(r.w, r.h))}</a>`).join('')}</div>
      ` : ''}
    `;
    return;
  }

  const primary = entries[0];
  const prov = primary.provenance || {};
  const tables = await Promise.all(entries.map(async (e) => {
    if (!['noun', 'verb', 'adj'].includes(e.pos)) return null;
    return ctx.wasm.call(`inflect_${e.pos}`, { lemma: word }).catch(() => null);
  }));
  const library = await libraryWords(ctx, entries);
  const diagnostics = distinguishingForms(entries, tables);
  const hasDoublet = entries.some((e) => e.provenance?.ocs_doublet || e.provenance?.doublet_of);

  // Distinguishing cells precede the full tables.
  const tocItems = entries.map((e, idx) => {
    const n = e.h || idx + 1;
    const posQ = e.pos_qru || ctx.posLabel(e.pos);
    const gloss = library[idx].reading?.meaning || e.senses?.[0]?.glosses?.[0];
    const hint = entries.length > 1 && gloss ? `: ${esc(gloss.slice(0, 48))}${gloss.length > 48 ? '...' : ''}` : '';
    const diag = diagnostics[idx] ? ` <b>${esc(diagnostics[idx])}</b>` : '';
    return `<li value="${n}"><a href="${articleHash(e.word, n)}">${esc(posQ)}${hint}${diag}</a></li>`;
  }).join('');

  const showAll = subTab === ROUTES.sub.statja;
  const showPara = showAll || subTab === ROUTES.sub.paradigma;
  const showZakon = showAll || subTab === ROUTES.sub.zakon;

  // Multiple homonyms can share a part of speech.
  const sectionsHtml = await Promise.all(entries.map(async (entry, idx) => {
    const n = entry.h || idx + 1;
    const p = entry.provenance || {};
    const posQ = entry.pos_qru || ctx.posLabel(entry.pos);
    const layerShort = p.layer_short || ctx.layerShort(p.layer);
    const layerFull = p.layer_qru || ctx.layerLabel(p.layer);
    const senses = (Array.isArray(entry.senses) ? entry.senses : []).filter((s) => (s.glosses || []).join('').trim());
    const seenDerived = new Set([String(entry.word || '').toLowerCase()]);
    const derived = (entry.derived_words || []).filter((dw) => {
      const k = String(dw).toLowerCase();
      if (!k || k.includes('-') || k.includes(' ') || seenDerived.has(k)) return false;
      seenDerived.add(k);
      return true;
    }).slice(0, 32);
    if (!entry.syllables) {
      try {
        entry.syllables = (await ctx.wasm.call('syllabify', { word: entry.word })).syllables || [];
      } catch {
        entry.syllables = [];
      }
    }
    const proto = p.layer_short === 'S1' && p.source_etymon?.replace(/ \(\d+\)$/, '');
    const reflex = !ctx.nested && showZakon && proto && proto.startsWith('*')
      ? await reflexes(ctx, proto, entry.word, p.reflexes, ['adj', 'adjective'].includes(entry.pos)) : { html: '', data: null };
    const etymTreeHtml = !ctx.nested && showZakon ? renderEtymTreeSvg(entry, reflex.data, derived, esc) : '';
    const steps = Array.isArray(p.derivation_steps) ? p.derivation_steps : [];
    const srcCounts = p.source_counts && typeof p.source_counts === 'object' ? Object.entries(p.source_counts) : [];

    const canInflect = ['noun', 'adj', 'adjective', 'verb'].includes(entry.pos);
    const openParadigm = subTab === ROUTES.sub.paradigma || (!ctx.nested && showAll && (n === (h || 1) || (idx === 0 && ctx.surface)));
    const paradigmHtml = (showPara && canInflect)
      ? await buildLiveParadigmHtml(ctx, entry.pos, entry.word, { table: tables[idx] })
      : '';

    return `
      <section ${ctx.nested ? '' : `id="sec-pos-${n}"`} data-pos="${esc(entry.pos)}" data-word="${esc(word)}">
        <h2 class="wiki-h2">${entries.length > 1 ? `${n}. ` : ''}${esc(posQ)} <span class="layer-tag ${layerBadgeClass(p.layer)}">${esc(layerShort)}</span>${coreMark(entry, esc)}</h2>

        <div class="meta-strip">
          <span><b>${esc(entry.word)}</b></span>
          ${diagnostics[idx] ? `<span class="gold">${esc(diagnostics[idx])}</span>` : ''}
          ${entry.syllables?.length ? `<span class="dim">${esc(t('article.syllables'))} <span class="bone">${esc(entry.syllables.join('·'))}</span></span>` : ''}
        </div>

        ${showAll ? `
          ${libraryHtml(library[idx], entry, esc)}
          ${senses.length ? `<ol class="def-list">${senses.map((s) => {
            const tags = (s.tags || []).map((tg) => `<span class="tag-chip">${esc(tg)}</span> `).join('');
            const sl = s.source_langs || [];
            const langs = sl.length
              ? ` <span class="dim" title="${esc(sl.join(', '))}">[${esc(sl.slice(0, 3).join(', '))}${sl.length > 3 ? ` +${sl.length - 3}` : ''}]</span>`
              : '';
            const text = (s.glosses || []).map((g) => g.split(', ').map((w) => {
              const target = s.sections?.[w];
              return `<a class="wikilink" href="${articleHash(w, target)}">${esc(articleLabel(w, target))}</a>`;
            }).join(', ')).join('; ');
            return `<li>${tags}${text || '<span class="dim">—</span>'}${langs}</li>`;
          }).join('')}</ol>` : library[idx].reading ? '' : `<p class="dim">${esc(t('article.no_glosses'))}</p>`}
        ` : ''}

        ${showZakon ? `
          <h3 class="wiki-h3">${esc(t('article.etym_heading'))}</h3>
          ${originHtml(entry, esc, fmtNum)}
          <p>
            <span class="gold">${esc(layerFull)}</span>
            ${p.tier_qru ? ` · <span class="dim">${esc(p.tier_qru)}</span>` : ''}
            ${p.confidence_qru ? ` · <span class="dim">${esc(p.confidence_qru)}</span>` : ''}.
            ${p.source_etymon && !(p.source_etymon.startsWith('root:') && library[idx].roots.length) ? ` ${esc(t('article.etym_root'))} ${proto ? `<a class="wikilink" href="${articleHash(proto)}">${esc(p.source_etymon)}</a>` : `<code>${esc(p.source_etymon)}</code>`}.` : ''}
            ${p.pie_root ? ` ${esc(t('article.etym_pie'))} <b>${esc(p.pie_root)}</b>.` : ''}
            ${p.pbs_etymon ? ` ${esc(t('article.etym_pbs'))} <b>${esc(p.pbs_etymon)}</b>.` : ''}
            ${p.ocs_doublet ? ` ${esc(t('article.etym_ocs'))} <a class="wikilink" href="${articleHash(p.ocs_doublet)}">${esc(p.ocs_doublet)}</a>.` : ''}
            ${p.doublet_of ? ` ${esc(t('article.etym_doublet_of'))} <a class="wikilink" href="${articleHash(p.doublet_of)}">${esc(p.doublet_of)}</a>.` : ''}
          </p>
          ${reflex.html}
          ${etymTreeHtml}
          ${srcCounts.length ? `<p class="dim">${esc(t('article.attested'))} ${srcCounts.map(([l, c]) => `${esc(l)} (${fmtNum(c)})`).join(' · ')}</p>` : ''}
          ${steps.length ? `
            <details class="wiki-box" ${subTab === ROUTES.sub.zakon ? 'open' : ''} ${subTab === ROUTES.sub.zakon && idx === 0 ? 'data-target' : ''}>
              <summary>${esc(t('article.proof_chain', { n: steps.length }))}</summary>
              <div class="box-body">
                <ol class="def-list">${steps.map((st) => `<li class="mono"><button type="button" data-law="${esc(st.split(':')[0])}">${esc(st)}</button></li>`).join('')}</ol>
              </div>
            </details>
          ` : ''}
        ` : ''}

        ${showPara && paradigmHtml ? `
          <h3 class="wiki-h3">${esc(entry.pos === 'verb' ? t('article.conjugation') : t('article.declension'))}</h3>
          <details class="wiki-box" ${openParadigm ? 'open' : ''} ${subTab === ROUTES.sub.paradigma && idx === 0 ? 'data-target' : ''}>
            <summary>${esc(t('article.full_paradigm', { word: entry.word }))}</summary>
            <div class="box-body">${paradigmHtml}</div>
          </details>
        ` : ''}

        ${showAll && !ctx.nested && ((entry.word_family_root && entry.word_family_root !== entry.word) || derived.length) ? `
          <h3 class="wiki-h3">${esc(t('article.related_heading'))}</h3>
          <p>
            ${entry.word_family_root && entry.word_family_root !== entry.word ? `${esc(t('article.etym_root'))} <a class="wikilink" href="${articleHash(entry.word_family_root)}">${esc(entry.word_family_root)}</a>. ` : ''}
            ${derived.length ? derived.map((dw) => `<a class="wikilink" href="${articleHash(dw)}">${esc(dw)}</a>`).join(' · ') : ''}
          </p>
        ` : ''}
      </section>
    `;
  }));

  const cats = new Set([t('ui.lang.qru')]);
  for (const e of entries) {
    cats.add(e.pos_qru || ctx.posLabel(e.pos));
    if (e.provenance?.layer_qru) cats.add(e.provenance.layer_qru);
  }
  if (hasDoublet) cats.add(t('article.cat_doublets'));
  if (/^[A-Z]/.test(primary.word)) cats.add(t('article.cat_animate'));
  if (primary.word.endsWith("'")) cats.add(t('article.cat_marked'));

  container.innerHTML = `
    <h1 class="article-title">
      <span>${esc(primary.word)} <button type="button" class="mini-btn speak-btn" data-speak="${esc(primary.word)}" aria-pressed="false" aria-label="${esc(primary.word)}">♪</button></span>
      ${entries.length === 1 ? `<span class="layer-tag ${layerBadgeClass(prov.layer)}">${esc(prov.layer_short || ctx.layerShort(prov.layer))}</span>` : ''}
    </h1>
    ${ctx.nested ? '' : `<div class="article-sub">${esc(t('article.from_slovnik'))} · ${esc(entries.length > 1 ? t('article.sections_count', { n: entries.length }) : (primary.pos_qru || ctx.posLabel(primary.pos)))}</div>`}
    ${seeAlso}
    ${!ctx.nested && showAll ? `
      <nav class="wiki-toc" aria-label="${esc(t('article.toc_title'))}">
        <div class="toc-title">${esc(t('article.toc_title'))}</div>
        <ol>${tocItems}</ol>
        <div class="rope" aria-hidden="true">─•─╬─•─</div>
        <div class="dim">
          <a href="${specialHash('sklonjenije', primary.word)}">${esc(t('article.inflect_link'))}</a> ·
          <a href="${specialHash('fonologija', primary.word)}">${esc(t('article.sound_laws_link'))}</a>
        </div>
      </nav>
    ` : ''}
    ${sectionsHtml.join('<div class="rope" aria-hidden="true">─•─•─•─•─╬─•─•─•─•─</div>')}
    ${!ctx.nested && showAll ? `
      <details class="wiki-box" data-corpus="${esc(ctx.surface || word)}"><summary>${esc(t('rail.bible_corpus'))}</summary></details>
    ` : ''}
    ${ctx.nested ? '' : `
      <div class="catlinks">
        <strong>${esc(t('article.categories'))}</strong>
        ${[...cats].map((c) => `<span>${esc(c)}</span>`).join(' | ')}
      </div>
    `}
  `;
}

// Search increasing widths over distinct partitions of same-POS readings.
// Equal tables need provenance: no inflection can separate them.
export function distinguishingForms(entries, tables) {
  const labels = entries.map(() => '');
  for (const pos of ['noun', 'verb']) {
    const ids = entries.flatMap((e, i) => e.pos === pos && tables[i] ? [i] : []);
    if (ids.length < 2) continue;
    const rows = ids.map(i => pos === 'noun' ? tables[i].paradigm :
      [...tables[i].non_past, ...tables[i].l_participle, ...tables[i].imperative]);
    const columns = new Map();
    rows[0].forEach((_, j) => {
      const forms = rows.map(row => row[j]?.form);
      const partition = forms.map(f => forms.indexOf(f)).join(',');
      if (!columns.has(partition)) columns.set(partition, forms);
    });
    const count = cols => new Set(ids.map((_, i) => cols.map(col => col[i]).join(' '))).size;
    const all = [...columns.values()];
    const goal = count(all);
    let best = all;
    function visit(cols, start) {
      if (cols.length >= best.length) return;
      if (count(cols) === goal) { best = cols; return; }
      for (let j = start; j < all.length; j++) visit([...cols, all[j]], j + 1);
    }
    visit([], 0);
    ids.forEach((id, i) => { labels[id] = best.map(col => col[i]).join(' · '); });
  }
  return labels;
}
