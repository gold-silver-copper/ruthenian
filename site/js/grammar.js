// Slovnik — Prilozzjenije:Grammatika
// The grammar as the code states it. Everything shown here is read from
// ./grammatika/grammatika.json, which `cargo run -p ruthenian-grammar` writes
// from the doc comments and declarations of the language crates. This file
// only lays that out: it holds no rule, example or explanation of its own.

const KIND = {
  fn: 'funkcija', const: 'konstanta', static: 'konstanta', struct: 'struktura', enum: 'pjerjeczisljenije',
  variant: 'znaczenije', field: 'polje', rule: 'pravilo', type: 'tip', trait: 'svojstvo', mod: 'modulj',
  macro: 'makros', impl: 'rjealizacija',
};

let grammarPromise = null;
function loadGrammar() {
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
      <h3 class="gram-name"><span class="dim">${esc(KIND[e.kind] || e.kind)}</span> <code>${esc(e.name)}</code></h3>
      ${e.doc ? `<div class="gram-doc">${renderDoc(e.doc, esc)}</div>` : '<p class="copper">Bjez kommjentarija.</p>'}
      ${code}
    </section>`;
}

/// The index of the grammar, or one module of it.
export async function renderGrammar(container, ctx, param) {
  const { esc, fmtNum } = ctx;
  let modules;
  try {
    modules = await loadGrammar();
  } catch {
    container.innerHTML = `<h1 class="article-title"><span>Prilozzjenije:Grammatika</span></h1><div class="err-box">Grammatika nje zagruzzena.</div>`;
    return;
  }
  const chosen = param ? modules.find((m) => moduleId(m) === param) : null;

  if (chosen) {
    const at = modules.indexOf(chosen);
    const link = (m, label) => (m ? `<a href="#/Prilozzjenije:Grammatika/${esc(moduleId(m))}">${label} ${esc(moduleId(m))}</a>` : '');
    container.innerHTML = `
      <h1 class="article-title"><span>${esc(moduleId(chosen))}</span><span class="layer-tag">${fmtNum(chosen.entries.length)}</span></h1>
      <div class="article-sub"><a href="#/Prilozzjenije:Grammatika">Grammatika</a> · <code>crates/${esc(chosen.krate)}/src/${esc(chosen.file)}</code></div>
      <div class="gram-doc gram-module">${renderDoc(chosen.doc, esc)}</div>
      ${chosen.entries.map((e) => renderEntry(e, esc)).join('')}
      <p class="gram-nav">${link(modules[at - 1], '←')} ${link(modules[at + 1], '→')}</p>`;
    return;
  }

  const crates = [...new Set(modules.map((m) => m.krate))];
  const total = modules.reduce((n, m) => n + m.entries.length, 0);
  container.innerHTML = `
    <h1 class="article-title"><span>Prilozzjenije:Grammatika</span><span class="layer-tag">${fmtNum(total)}</span></h1>
    <div class="article-sub">${esc(firstLine(modules.find((m) => m.krate === 'ruthenian-core' && m.file === 'lib.rs')?.doc) || '')}</div>
    ${crates.map((k) => {
      const own = modules.filter((m) => m.krate === k);
      const lib = own.find((m) => m.file === 'lib.rs');
      return `
        <h2 class="wiki-h2"><code>${esc(k)}</code></h2>
        ${lib ? `<p>${inline(firstLine(lib.doc), esc)} <a href="#/Prilozzjenije:Grammatika/${esc(moduleId(lib))}">→</a></p>` : ''}
        <div class="scroll-x"><table class="wikitable">
          <tbody>${own.filter((m) => m !== lib).map((m) => `
            <tr>
              <th><a class="wikilink" href="#/Prilozzjenije:Grammatika/${esc(moduleId(m))}">${esc(m.file.replace(/\.rs$/, ''))}</a></th>
              <td>${inline(firstLine(m.doc), esc)}</td>
              <td class="dim">${fmtNum(m.entries.length)}</td>
            </tr>`).join('')}
          </tbody>
        </table></div>`;
    }).join('')}`;
}
