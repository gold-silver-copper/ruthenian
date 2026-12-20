function network(pairs, esc) {
  const names = [...new Set(pairs.flatMap(p => [p.concept_a,p.concept_b]))];
  const nodes = names.map((name,i) => {
    const t = i * 2 * Math.PI / names.length;
    return {name,x:400+216*Math.cos(t),y:241+210*Math.sin(t)};
  });
  const max = Math.max(1,...pairs.map(p => p.weight));
  return `<svg class="svg-panel" width="100%" viewBox="0 0 800 486" fill="currentColor" aria-label="Sjetj ponjatij">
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
  container.innerHTML = `<h2 class="station-header">12 · Ljeksiczeskaja sjemantika</h2>
    <aside class="embarrassing-callout">${esc(fmtNum(d.polysemous_qru_headwords))} rusinskih slov objedinjajut njeskoljko ponjatij. Kompiljator nje razliczajet mnogoznacznostj i omonimiju.</aside>
    <section class="card"><h3>Obszczije slova · ${esc(fmtNum(d.total_concepts))} ponjatij</h3>
    <p>Tolszczina liniji pokazivajet czislo obszczih slov. Vybjeritje uzjel dlja poiska ili liniju dlja primjerov.</p>
    <input type="search" class="input" placeholder="Poisk par ponjatij" aria-label="Poisk ponjatij"><div></div>
    <select class="select" style="max-width:100%" aria-label="Para"></select><div aria-live="polite"></div><div class="table-wrap" style="max-height:24rem"></div></section>
    <section class="card"><h3>§12.4 · Sopjerniczestvo sinonimov</h3><p>S1 nasljedije i knizznyje dubljety · S2 proizvodnyje slova · S3 knizznyje zaimstvovanija · S4 sovrjemjennyje zaimstvovanija · S5 zapasnyje formy</p>
    <select class="select" style="max-width:100%" aria-label="Ponjatije">${groups.map(g => `<option>${esc(g.concept)}</option>`).join('')}</select><div></div></section>`;
  const input = container.querySelector('input');
  const [select,group] = container.querySelectorAll('select');
  const graph = input.nextElementSibling;
  for (const card of container.querySelectorAll('section')) card.addEventListener('click', e => {
    const el = e.target.closest('[data-word]');
    if (el) ctx.openEntry(el.dataset.word);
  });
  group.onchange = () => {
    const g = groups[group.selectedIndex];
    group.nextElementSibling.innerHTML = g ? g.candidates.map((c,i) => `<p>#${i+1} ${entry(c.word)} ${esc(c.pos_qru)} <span class="badge badge-layer${Number(c.layer[5])}">${esc(c.layer_qru)}</span> ${esc(c.tier_qru)} · ocjenka ${esc(String(c.rank_score))}</p>`).join('') : 'Njet grupp.';
  };
  group.onchange();
  input.oninput = () => {
    const query = input.value.trim().toLowerCase();
    const filtered = pairs.filter(p => [p.concept_a,p.concept_b].some(c => c.toLowerCase().includes(query)));
    select.innerHTML = filtered.map(p => `<option>${esc(`${p.concept_a} ↔ ${p.concept_b} · ${p.weight}`)}</option>`).join('');
    select.nextElementSibling.nextElementSibling.innerHTML = `<table class="data-table"><tr><th>Ponjatije</th><th>Parnoje ponjatije</th><th>Czislo slov</th><th>Obszczije slova</th></tr>
      ${filtered.map(p => `<tr><td>${esc(p.concept_a)}</td><td>${esc(p.concept_b)}</td><td>${Number(p.weight)}</td><td>${p.shared_headwords.map(entry).join(' ')}</td></tr>`).join('')}</table>`;
    select.onchange = () => {
      const p = filtered[select.selectedIndex];
      select.nextElementSibling.innerHTML = p ? `<p>${Number(p.weight)} obszczih slov · primjery</p>${p.shared_headwords.map(entry).join('')}` : 'Njet sovpadjenij.';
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
