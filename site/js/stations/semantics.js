function network(pairs, esc) {
  const names = [...new Set(pairs.flatMap(p => [p.concept_a,p.concept_b]))];
  const nodes = names.map((name,i) => {
    const t = i * 2 * Math.PI / names.length;
    return {name,x:400+216*Math.cos(t),y:241+210*Math.sin(t)};
  });
  const max = Math.max(1,...pairs.map(p => p.weight));
  return `<svg class="svg-panel" width="100%" viewBox="0 0 800 486" fill="currentColor" aria-label="Concept network">
    ${pairs.map((p,i) => {
      const a = nodes[names.indexOf(p.concept_a)], b = nodes[names.indexOf(p.concept_b)];
      const curve = `M${a.x} ${a.y} Q400 241 ${b.x} ${b.y}`;
      return `<g data-edge="${i}" style="cursor:pointer" fill="none"><title>${esc(`${p.concept_a} ↔ ${p.concept_b} · ${p.weight}`)}</title><path d="${curve}" stroke="transparent" stroke-width="18"/><path d="${curve}" stroke="#24a49d" stroke-opacity=".72" stroke-width="${1+8*p.weight/max}"/></g>`;
    }).join('')}
    ${nodes.map(({x,y,name},i) => `<g data-node="${i}" style="cursor:pointer"><title>${esc(name)}</title><circle cx="${x}" cy="${y}" r="7" fill="#df9d38"/><text x="${x+(x<400?-12:12)}" y="${y+5}" text-anchor="${x<400?'end':'start'}">${esc(name.length > 18 ? name.slice(0,17)+'…' : name)}</text></g>`).join('')}</svg>`;
}

export async function render(container,ctx) {
  const {esc,fmtNum} = ctx;
  const d = await ctx.data.loadStation('colexification');
  const groups = d.synonym_layer_showcase || [];
  const pairs = d.colexification_pairs || [];
  const entry = word => `<button class="pill" data-word="${esc(word)}">${esc(word)}</button>`;
  container.innerHTML = `<h2 class="station-header">12 · Lexical semantics</h2>
    <aside class="embarrassing-callout">${esc(fmtNum(d.polysemous_qru_headwords))} QRU headwords link multiple short English concepts. The compiler does not separate genuine polysemy from homonym collisions.</aside>
    <section class="card"><h3>Colexification · ${esc(fmtNum(d.total_english_concepts))} English concepts</h3>
    <p>Edge width counts shared Ruthenian headwords, not languages. Cross-language splits are not in this export. Select a node to filter, or an edge for witnesses.</p>
    <input type="search" class="input" placeholder="Filter concept pairs" aria-label="Concept filter"><div></div>
    <select class="select" aria-label="Pair"></select><div aria-live="polite"></div></section>
    <section class="card"><h3>§12.4 · Competing synonyms</h3><p>Inherited L1 and OCS doublets · L2 derivatives · L3 learned loans · L4 modern loans · L5 fallback</p>
    <select class="select" aria-label="Synonym concept">${groups.map(g => `<option>${esc(g.concept)}</option>`).join('')}</select><div></div></section>`;
  const input = container.querySelector('input');
  const [select,group] = container.querySelectorAll('select');
  const graph = input.nextElementSibling;
  for (const card of container.querySelectorAll('section')) card.addEventListener('click', e => {
    const el = e.target.closest('[data-word]');
    if (el) ctx.openEntry(el.dataset.word);
  });
  group.onchange = () => {
    const g = groups[group.selectedIndex];
    group.nextElementSibling.innerHTML = g ? g.candidates.map((c,i) => `<p>#${i+1} ${entry(c.word)} ${esc(c.pos)} <span class="badge badge-layer${Number(c.layer[5])}">${esc(c.layer)}</span> ${esc(c.tier)} · rank score ${esc(String(c.rank_score))}</p>`).join('') : 'No groups available.';
  };
  group.onchange();
  input.oninput = () => {
    const query = input.value.trim().toLowerCase();
    const filtered = pairs.filter(p => [p.concept_a,p.concept_b].some(c => c.toLowerCase().includes(query)));
    select.innerHTML = filtered.map(p => `<option>${esc(`${p.concept_a} ↔ ${p.concept_b} · ${p.weight}`)}</option>`).join('');
    select.onchange = () => {
      const p = filtered[select.selectedIndex];
      select.nextElementSibling.innerHTML = p ? `<p>${Number(p.weight)} shared headwords · sample</p>${p.shared_headwords.map(entry).join('')}` : 'No pairs match.';
      const shown = filtered.slice(0,9);
      if (select.selectedIndex >= shown.length) shown.push(p);
      graph.innerHTML = network(shown,esc);
      const nodes = [...new Set(shown.flatMap(p => [p.concept_a,p.concept_b]))];
      graph.onclick = e => {
        const edge = e.target.closest('[data-edge]'), node = e.target.closest('[data-node]');
        if (edge) {
          select.selectedIndex = filtered.indexOf(shown[edge.dataset.edge]);
          select.onchange();
        } else if (node) {
          input.value = nodes[node.dataset.node];
          input.oninput();
        }
      };
    };
    select.onchange();
  };
  input.oninput();
}
