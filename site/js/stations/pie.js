const cognates = [['Sanskrit','sanskrit_cognates'],['Latin','latin_cognates'],['Ancient Greek','greek_cognates']];

export async function render(container,ctx) {
  const {esc} = ctx;
  const roots = await ctx.data.loadStation('pie_roots');
  const missing = roots.filter(r => !r.pbs_forms?.length).length;
  container.innerHTML = `<h2 class="station-header">16 · Etymological roots</h2>
    <aside class="embarrassing-callout">${missing}/${roots.length} showcased roots lack an exported Balto-Slavic link. Only ranked PIE families are exported, so the share of all Proto-Slavic roots with uncertain or substrate origins is unknown.</aside>
    <section class="card"><div class="form-row"><input class="input" type="search" aria-label="Search roots" placeholder="Root, gloss, reflex or cognate">
    <select class="select" aria-label="Require cognate"><option value="">Any family</option>${cognates.map(([name,k]) => `<option value="${k}">With ${esc(name)}</option>`).join('')}</select></div>
    <label>Family <select class="select" aria-label="Family"></select></label><div></div></section>`;
  const [filter, select] = container.querySelectorAll('select');
  const input = container.querySelector('input'), out = select.parentElement.nextElementSibling;
  function search() {
    const q = input.value.trim().toLowerCase();
    const matches = roots.filter(r => (!filter.value || r[filter.value]?.length) && Object.values(r).flat().some(s => String(s).toLowerCase().includes(q)));
    select.innerHTML = matches.map(r => `<option>${esc(`${r.pie_root} · ${r.gloss}`)}</option>`).join('');
    select.onchange = () => {
      const r = matches[select.selectedIndex];
      if (!r) { out.textContent = 'No matching families.'; return; }
      const stages = [['PIE',[r.pie_root]],['Proto-Balto-Slavic',r.pbs_forms],['Proto-Slavic',r.psl_forms],['Ruthenian',r.ruthenian_descendants]];
      out.innerHTML = `<h3>${esc(r.pie_root)} · ${esc(r.gloss)}</h3><p>Family-level links, not a claim that every form derives directly from the preceding one.</p>
        <div class="table-wrap"><table class="data-table"><tr>${stages.map(([name],i) => `<th>${i?'→ ':''}${esc(name)}</th>`).join('')}</tr><tr>
        ${stages.map(([,forms],i) => `<td>${forms?.map(x => i === 3 ? `<button class="pill">${esc(x)}</button>` : esc(x)).join('<br>') || '—'}</td>`).join('')}</tr></table></div>
        <div class="card-grid">${cognates.map(([lang,k]) => `<div class="card"><h4>${esc(lang)}</h4>${esc(r[k]?.join(' · ') || 'No exported cognates')}</div>`).join('')}</div>`;
      out.querySelectorAll('button').forEach((b,i) => b.onclick = () => ctx.openEntry(r.ruthenian_descendants[i]));
    };
    select.onchange();
  }
  input.oninput = filter.onchange = search;
  search();
}
