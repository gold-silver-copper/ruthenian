// Slovnik — the language library (`crates/ruthenian`) in the articles, the search and the syntax page.
//
// The library knows roots and laws; the compiled dictionary knows where a word is attested. A built
// reading leads an article only if its root lies on the attested way of that word.

import { articleHash } from './data.js';
import { t } from './strings.js';

const link = (word, esc) => `<a class="wikilink" href="${articleHash(word)}">${esc(word)}</a>`;

// Proto-Slavic words on the attested way of an entry. A way found by rule proves nothing.
function etymons(entry) {
  const o = entry.origin;
  if (!o || o.w) return [];
  const own = (o.r || []).map(([id]) => id).filter((id) => id.startsWith('sla-pro:')).map((id) => id.slice(8));
  const steps = (o.p || []).flat().map((s) => s.split('|')).filter((s) => s[1] === 'sla-pro').map((s) => s[2]);
  return [...new Set([...own, ...steps].map((s) => s.replace(/^\*/, '')))];
}

/** What the library says about each entry of one headword: `{ reading, roots }`. */
export async function libraryWords(ctx, entries) {
  const found = await Promise.all(entries.map((e) =>
    ctx.wasm.call('lib_word', { word: e.word, etymons: etymons(e) }).catch(() => ({ readings: [], roots: [] }))));
  const own = found.map((f, i) => f.readings.filter((r) => r.pos === entries[i].pos));
  return found.map((f, i) => {
    const attested = own[i].find((r) => r.attested);
    // A stored word without a known way belongs to the only entry of its class.
    const alone = entries.filter((e) => e.pos === entries[i].pos).length === 1;
    return { reading: attested || (alone ? own[i][0] : null) || null, roots: f.roots };
  });
}

const rootHtml = (root, word, esc) => `${root.form === word ? `<b>${esc(root.form)}</b>` : link(root.form, esc)}
  <span lang="en">“${esc(root.gloss)}”</span> <span class="dim" lang="sla">${esc(root.etymon)}</span>`;

/** The head of an article section. */
export function libraryHtml({ reading, roots }, entry, esc) {
  if (!reading && !roots.length) return '';
  const shown = reading ? [reading.root, ...roots.filter((r) => r.form !== reading.root.form && reading.affixes.length && reading.literal.includes(r.gloss))] : roots;
  const affixes = (reading?.affixes || []).map((a) => `<b class="mono gold">${esc(a)}</b>`).join(' ');
  const literal = reading && reading.affixes.length && reading.literal !== reading.meaning;
  return `<div class="origin library" data-built="${reading ? !reading.meaning : ''}">
    ${reading?.meaning ? `<p class="library-meaning" lang="en"><b>${esc(reading.meaning)}</b></p>` : ''}
    <p><span class="dim">${esc(t('article.etym_root'))}</span> ${shown.map((r) => rootHtml(r, entry.word, esc)).join(' · ')}${affixes ? ` ${affixes}` : ''}</p>
    ${literal ? `<p class="dim"><span>${esc(t('root.by_rule'))}:</span> <span lang="en">“${esc(reading.literal)}”</span></p>` : ''}
  </div>`;
}

/** Finds stored words by form or by English meaning, for the search. */
export function createLibraryIndex(wasm) {
  let rows = null;
  const load = () => {
    rows ||= wasm.call('lib_stored').catch(() => { rows = null; return []; });
    return rows;
  };
  return {
    async has() {
      return new Set((await load()).map(([form, pos]) => `${form}\0${pos}`));
    },
    async byMeaning(query) {
      const q = query.toLowerCase().replace(/^to /, '');
      return (await load()).filter(([, , glosses]) => glosses.includes(q))
        .sort((a, b) => a[2].indexOf(q) - b[2].indexOf(q))
        .map(([w, p, glosses]) => ({ w, p, g: glosses.join(', ') }));
    },
  };
}

const TREES = ['(vidjetj ja (zvjezda mal))', '(ljubitj ja (kniga (czitatj Bratr izze)))', '(spatj (Kot czern 3))', '(know I truth)'];
const TEXTS = ['Moja sjestra ljubit svoj staryj dom.', 'Czto vidisz?'];

export const sentenceForm = (esc) => `
  <div class="chips" id="lib-pre">${[...TREES, ...TEXTS].map((s) => `<button type="button">${esc(s)}</button>`).join('')}</div>
  <div class="form-row">
    <input id="lib-in" type="text" value="${esc(TREES[0])}" spellcheck="false" autocapitalize="off" style="flex:1;min-width:220px" aria-label="${esc(t('syntax.input_aria'))}" />
    <button type="button" class="btn" id="lib-go">→</button>
  </div>
  <div id="lib-out" aria-live="polite"></div>`;

function writtenHtml(d, esc) {
  const unknown = d.unknown.length ? `<div class="err-box">✗ ${d.unknown.map((w) => `<b>${esc(w)}</b>`).join(', ')}</div>` : '';
  const said = d.text ? `<div class="said-box"><b>${esc(d.text)}</b>
    <button type="button" class="mini-btn speak-btn" data-speak="${esc(d.text)}" aria-pressed="false" aria-label="${esc(d.text)}">♪</button>
    <div class="mono dim">${esc(d.tree)}</div><div class="dim" lang="en">${esc(d.literal)}</div></div>` : '';
  const clashes = d.clashes.map((c) => `<div class="err-box">✗ <b>${esc(c.node)}</b>: <span lang="en">${esc(c.refused)}</span></div>`).join('');
  const open = d.open.map((o) => `<div class="origin"><p>? <b>${esc(o.node)}</b> = ${esc(o.taken)}</p>
    ${o.others.map(([name, text]) => `<p><span class="gold">${esc(name)}</span> → ${esc(text)}</p>`).join('')}</div>`).join('');
  const why = d.why.length ? `<details class="wiki-box"><summary>${esc(t('root.by_rule'))} (${d.why.length})</summary>
    <ol class="box-body def-list">${d.why.map((r) => `<li><b>${esc(r.node)}</b> ${esc(r.left.join(' / '))} <span class="dim" lang="en">${esc(r.because)}</span></li>`).join('')}</ol></details>` : '';
  return unknown + said + clashes + open + why;
}

/** A tree becomes a sentence; a sentence becomes its trees. */
export function bindSentenceForm(container, ctx) {
  const { esc } = ctx;
  const input = container.querySelector('#lib-in');
  const out = container.querySelector('#lib-out');
  async function run() {
    const text = input.value.trim();
    if (!text) { out.innerHTML = ''; return; }
    try {
      if (text.startsWith('(')) {
        out.innerHTML = writtenHtml(await ctx.wasm.call('lib_write', { source: text }), esc);
      } else {
        // One tree is one reading, even if English has several words for it.
        const byTree = new Map();
        for (const r of await ctx.wasm.call('lib_read', { text })) {
          byTree.set(r.tree, [...(byTree.get(r.tree) || []), r.english]);
        }
        const rows = [...byTree].map(([tree, english]) => ({ tree, english: english.join(' / ') }));
        out.innerHTML = rows.length ? rows.map((r) => `<div class="said-box"><span lang="en">${esc(r.english)}</span><div class="mono dim">${esc(r.tree)}</div></div>`).join('')
          : `<div class="err-box">✗ ${esc(text)}</div>`;
      }
    } catch (err) {
      out.innerHTML = `<div class="err-box">${esc(err.message || String(err))}</div>`;
    }
  }
  container.querySelector('#lib-pre').onclick = (e) => {
    if (e.target.tagName === 'BUTTON') { input.value = e.target.textContent; run(); }
  };
  container.querySelector('#lib-go').onclick = run;
  input.onkeydown = (e) => { if (e.key === 'Enter') run(); };
  return run();
}
