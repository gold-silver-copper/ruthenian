const branches = ['Sanskrit','Latinskij','Drjevnjegrjeczeskij'];

export async function render(container,ctx) {
  const {esc} = ctx;
  const roots = await ctx.data.loadStation('pie_roots');
  const missing = roots.filter(r => !r.pbs_forms.length).length;
  container.innerHTML = `<h2 class="station-header">16 · Praindojevropjejskije korni</h2>
    <aside class="embarrassing-callout">Dlja ${missing} iz ${roots.length} kornjej nje ukazana prabaltoslavjanskaja forma. Formy odnogo gnjezda nje objazatjeljno proishodjat odna ot drugoj.</aside>
    <section class="card"><div class="form-row"><input class="input" type="search" aria-label="Poisk kornjej" placeholder="Korjenj, znaczenije ili forma">
    <select class="select" aria-label="Vjetvj"><option value="">Vsje vjetvi</option>${branches.map(name => `<option>${esc(name)}</option>`).join('')}</select></div>
    <p aria-live="polite"></p><div class="table-wrap"><table class="data-table"><thead><tr>
      <th>Korjenj</th><th>Znaczenije</th><th>Prabaltoslavjanskij</th><th>Praslavjanskij</th><th>Rusinskije potomki</th>${branches.map(n => `<th>${esc(n)}</th>`).join('')}
    </tr></thead><tbody></tbody></table></div></section>`;
  const filter = container.querySelector('select'), input = container.querySelector('input');
  const out = container.querySelector('tbody');
  const forms = list => list.map(esc).join('<br>') || '—';
  function search() {
    const q = input.value.trim().toLowerCase();
    const matches = roots.filter(r => (!filter.value || r.classical_branch_counts[filter.value] > 0) &&
      [r.pie_root,r.gloss,...r.pbs_forms,...r.psl_forms,...r.ruthenian_descendants].some(s => s.toLowerCase().includes(q)));
    container.querySelector('p').textContent = `Najdjeno kornjej: ${matches.length}`;
    out.innerHTML = matches.map(r => `<tr><th>${esc(r.pie_root)}</th><td>${esc(r.gloss)}</td><td>${forms(r.pbs_forms)}</td><td>${forms(r.psl_forms)}</td>
      <td>${r.ruthenian_descendants.map(x => `<button class="pill">${esc(x)}</button>`).join(' ')}</td>
      ${branches.map(lang => `<td>${Number(r.classical_branch_counts[lang] ?? 0)}</td>`).join('')}</tr>`).join('');
  }
  out.onclick = e => { if (e.target.matches('button')) ctx.openEntry(e.target.textContent); };
  input.oninput = filter.onchange = search;
  search();
}
