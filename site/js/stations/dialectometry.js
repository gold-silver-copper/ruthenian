const language = code => code === 'cu' ? 'OCS' : code.toUpperCase();
const color = name => name === 'qru' ? '#be2349' : ['ru','uk','be'].includes(name) ? '#149e94' : ['pl','cs'].includes(name) ? '#9481df' : '#db9538';

function cladogram({names,branches},esc) {
  let next = 0;
  function layout(id,depth) {
    const children = branches.filter(b => b.parent === id).map(b => ({...layout(b.child,depth+1),length:b.length}));
    const y = children.length ? children.reduce((sum,c) => sum+c.y,0)/children.length : 26 + 50*next++;
    return {children,id,x:10+105*depth,y};
  }
  const root = layout(branches.at(-1)?.parent ?? 0,0);
  function draw({x,y,children,id}) {
    if (!children.length) return `<text x="${x+5}" y="${y+5}" fill="${color(names[id])}" font-weight="bold">${esc(language(names[id]))}</text>`;
    return children.map(c => `<g><title>Length ${Number(c.length)}</title><path d="M${x} ${y}V${c.y}H${c.x}" fill="none" stroke="currentColor"/><text x="${x+12}" y="${c.y-5}">${c.length.toFixed(4)}</text></g>${draw(c)}`).join('');
  }
  return `<svg class="svg-panel" width="100%" viewBox="0 0 ${names.length*105+70} ${50*names.length}" fill="currentColor" font-size="16" aria-label="Neighbor-joining cladogram">${draw(root)}</svg>`;
}

function scatter(points,esc) {
  const extent = axis => Math.max(...points.map(p => Math.abs(p[axis])),0.00001);
  const scale = Math.min(225/extent('x'),155/extent('y'));
  return `<svg class="svg-panel" width="100%" viewBox="0 0 600 380" fill="currentColor" aria-label="Classical MDS">
    <path d="M15 190H585 M300 12V368" stroke="currentColor" opacity=".3"/>
    ${points.map(p => `<g transform="translate(${300+scale*p.x} ${190-scale*p.y})"><title>${esc(`${p.name} · ${p.x}, ${p.y}`)}</title>
      <circle r="${p.name === 'qru' ? 10 : 6}" fill="${color(p.name)}" stroke="${p.name === 'qru' ? '#ffcd42' : 'none'}" stroke-width="3"/><text x="13" y="5">${esc(language(p.name))}</text></g>`).join('')}</svg>`;
}

function draw(out,{matrix,tree,points},esc) {
  const names = tree.names;
  const max = Math.max(...matrix.flat(),0.001);
  const i = names.indexOf('qru');
  const sorted = (matrix[i] || []).map((d,j) => ({d,j})).filter(p => p.j !== i).sort((a,b) => a.d-b.d);
  const describe = p => esc(`${language(names[p.j])} ${p.d}`);
  out.innerHTML = `${sorted.length ? `<aside class="embarrassing-callout">QRU distance · closest ${describe(sorted[0])} · farthest ${describe(sorted.at(-1))}. Lexical similarity is not descent.</aside>` : ''}
    <div class="table-wrap"><table class="data-table"><tr><th>Distance</th>${names.map(n => `<th>${esc(language(n))}</th>`).join('')}</tr>
    ${matrix.map((row,i) => `<tr><th>${esc(language(names[i]))}</th>${row.map((d,j) => `<td class="heatmap-cell" style="background:rgba(207,65,91,${0.65*d/max})" title="${esc(`${names[i]} ↔ ${names[j]}: ${d}`)}">${d.toFixed(3)}</td>`).join('')}</tr>`).join('')}</table></div>
    <div class="split-2"><div><h4>Neighbor joining · depth layout</h4>${cladogram(tree,esc)}
    <label>Newick · click to select <input readonly class="input mono" value="${esc(tree.newick)}"></label></div>
    <div><h4>Classical MDS · axes 1 &amp; 2</h4>${scatter(points,esc)}<p>QRU crimson · East teal · West violet · South gold</p></div></div>`;
  const box = out.querySelector('input');
  box.onclick = () => box.select();
}

export async function render(container,ctx) {
  const {esc} = ctx;
  const d = await ctx.data.loadStation('dialectometry');
  const modes = ['full','swadesh'].filter(k => d[`${k}_distance_matrix`]?.length);
  container.innerHTML = `<h2 class="station-header">11 · Lexicostatistics &amp; dialectometry</h2>
    <section class="card"><div class="tabs">${modes.map(k => `<button class="tab">${k === 'full' ? 'Full cognates' : 'Swadesh subset'} · ${Number(k === 'full' ? d.cognate_concept_count : d.swadesh_concept_count)}</button>`).join('')}</div><div></div></section>
    <section class="card"><h3>Feature provenance</h3><div class="table-wrap"><table class="data-table"><tr><th>Isogloss</th><th>Source</th>${d.languages.map(n => `<th>${esc(language(n))}</th>`).join('')}</tr>
    ${(d.isogloss_matrix || []).map(f => `<tr><th>${esc(f.feature)}</th><td>${esc(f.ruthenian_source)}</td>${d.languages.map(n => `<td>${esc(f.values[n] || '—')}</td>`).join('')}</tr>`).join('')}</table></div>
    <p>Further correspondences: productive vocative (Ukrainian / OCS); nasal vowels (Polish etymological evidence).</p></section>
    <section class="card"><h3>Recompute · aligned wordlists</h3><p>One language per line. Keep concepts in the same column and use comparable spelling.</p><form>
    <textarea class="textarea mono" rows="5" aria-label="Aligned lists">qru voda noczj ruka dom
ru voda noch ruka dom
uk voda nich ruka dim
pl woda noc reka dom</textarea><button class="btn btn-primary">Compute NJ + MDS</button></form><div></div></section>`;
  const tabs = container.querySelectorAll('.tab');
  tabs.forEach((b,i) => b.onclick = () => {
    const k = modes[i];
    tabs.forEach(t => t.classList.toggle('tab-active', t === b));
    draw(b.parentElement.nextElementSibling, {matrix:d[`${k}_distance_matrix`], tree:d[`neighbor_joining_${k}`], points:d[`mds_${k}`]},esc);
  });
  tabs[0]?.click();
  const form = container.querySelector('form');
  form.onsubmit = async e => {
    e.preventDefault();
    const rows = form.querySelector('textarea').value.trim().split(/\n/).map(line => line.trim().split(/\s+/));
    const names = rows.map(r => r.shift());
    const out = form.nextElementSibling;
    if (rows.length !== 4 || new Set(names).size !== 4 || !rows[0].length || rows.some(r => r.length !== rows[0].length)) {
      out.textContent = 'Supply four distinct language codes with equal nonempty lists.';
      return;
    }
    try { draw(out,await ctx.wasm.call('dialectometry_compute',{names,lists:rows}),esc); }
    catch (err) { out.textContent = err.message; }
  };
}
