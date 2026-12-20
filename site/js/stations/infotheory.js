function entropy(report, esc, pct) {
  const {cells, conditional_entropy: rows} = report;
  const size = cells.length * 29 + 126;
  const values = rows.flat();
  const max = Math.max(...values, 0.00001);
  const mean = values.reduce((a,b) => a+b, 0) / Math.max(1, cells.length * (cells.length-1));
  const parts = report.optimal_principal_parts ?? report.principal_parts;
  const label = (i,j,h) => esc(`${cells[i]} → ${cells[j]}: ${h.toFixed(5)} bitov`);
  return `<p>${esc(String(report.paradigms))} paradigm · H(P) ${report.paradigm_entropy.toFixed(4)} bitov · srjednjeje H vnje diagonali ${mean.toFixed(4)} bitov · sinkrjetizm ${esc(pct(report.syncretism,2))}</p>
    <p>${report.optimal_principal_parts ? 'Minimaljnyj nabor form' : 'Posljedovatjeljnyj vybor form (minimum nje dokazan)'}: <b>${esc(parts.join(' · ') || 'nje trjebujutsja')}</b></p>
    <p>Izvjestnaja stroka → prjedskazyvajemyj stolbjec. Czem tjemnjeje, tjem vysze njeoprjedjeljennostj.</p>
    <div class="table-wrap"><svg class="svg-panel" width="${size}" viewBox="0 0 ${size} ${size}" font-size="11" fill="currentColor" aria-label="Uslovnaja entropija v bitah">
    ${cells.map((c,i) => `<text text-anchor="end" x="104" y="${129+i*29}">${esc(c)}</text><text transform="translate(${128+i*29} 104) rotate(-65)">${esc(c)}</text>`).join('')}
    ${rows.map((row,i) => row.map((h,j) => `<rect class="heatmap-cell" x="${110+j*29}" y="${110+i*29}" width="27" height="27" fill="hsl(340 65% ${92-62*h/max}%)"><title>${label(i,j,h)}</title></rect>`).join('')).join('')}</svg></div>`;
}

const reasons = {
  animacy_ambiguity:'Njejasnaja oduszjevljennostj', class_mark_ambiguity:'Njejasnyj znak klassa',
  learner_limit:'Prjedjel modjeli', rare_pattern:'Rjedkij obrazjec', spec_edge:'Osobyj sluczaj pravila',
};
const features = {
  nominative:'Im', vocative:'Zv', accusative:'Vin', genitive:'Rod', ablative:'Otl', dative:'Dat', instrumental:'Tv', locative:'Mist',
  singular:'Jed', dual:'Dv', plural:'Mn', masculine:'M', feminine:'Zz', neuter:'Sr', animate:'Odusz', inanimate:'Njeod',
  long:'Poln', short:'Krat', nonpast:'Njeprosz', imperative:'Pov', participle:'Pricz.l', first:'1', second:'2', third:'3',
};
function cellLabel(cell) {
  return cell.replace('non_past','nonpast').replace('l_participle','participle').split('_').map(k => features[k] || '—').join('.');
}

function flexion(panel, report, ctx) {
  const {esc, posLabel} = ctx;
  const rows = Object.entries(report.results || {});
  const baselines = Object.entries(report.baselines || {});
  const accuracy = p => p == null ? '—' : `${p.toFixed(5)}%`;
  const groups = [];
  for (const [pos, scores] of rows) {
    for (const condition of ['citation_marked','bare_surface']) {
      for (const [reason, group] of Object.entries(scores[condition].miss_audit || {})) {
        groups.push({label:`${posLabel(pos)} · ${condition === 'citation_marked' ? 'so znakami' : 'bjez znakov'} · ${reasons[reason] || 'Inoje'} (${group.count})`, witnesses:group.witnesses});
      }
    }
  }
  panel.innerHTML = `<h3>Slovoizmjenjenije · tocznostj pjervogo prjedskazanija na kontroljnoj vyborkje</h3>
    <aside class="embarrassing-callout">Potjerja tocznosti bjez znakov §2.1 (procentnyje punkty): ${rows.map(([pos,r]) => {
      const m = r.citation_marked;
      return `${esc(posLabel(pos))}: ${esc(String(r.gain_percentage_points ?? '—'))}; oszibki so znakami ${m.held_out_forms-m.top1_correct}/${Number(m.held_out_forms)}`;
    }).join(' · ')}</aside>
    <div class="table-wrap"><table class="data-table"><tr><th>Czastj rjeczi</th><th>Rusinskij so znakami</th><th>Rusinskij bjez znakov</th><th>Δ v bitah</th>${baselines.map(([k]) => `<th>${esc(k)}</th>`).join('')}</tr>
    ${rows.map(([pos,r]) => {
      const m = r.citation_marked.top1_accuracy, b = r.bare_surface.top1_accuracy;
      return `<tr><th>${esc(posLabel(pos))}</th><td>${accuracy(m)}</td><td>${accuracy(b)}</td><td>${m > 0 && b > 0 ? Math.log2(m/b).toFixed(6) : '—'}</td>${baselines.map(([,v]) => `<td>${accuracy(v[pos])}</td>`).join('')}</tr>`;
    }).join('')}</table></div>
    <p>Δ = log₂(tocznostj so znakami / tocznostj bjez znakov). Zaglavnaja bukva i apostrof dajut nje boljeje dvuh bitov na ljemmu.</p>
    <p class="muted">Orientiry iz raznyh korpusov s raznymi naborami form. ${esc(report.method)}</p><h4>Razbor oszibok</h4>${groups.length ? `<select class="select" style="max-width:100%" aria-label="Gruppa oszibok">${groups.map(g => `<option>${esc(g.label)}</option>`).join('')}</select><div class="table-wrap"></div>` : 'Njet oszibok dlja razbora.'}`;
  const select = panel.querySelector('select');
  if (!select) return;
  select.onchange = () => {
    select.nextElementSibling.innerHTML = `<table class="data-table"><tr><th>Ljemma</th><th>Kljetka</th><th>Ozzidajemaja forma</th><th>Prjedskazanije</th><th>Objasnjenije</th></tr>${groups[select.selectedIndex].witnesses.map(w => `<tr>${[w.lemma,cellLabel(w.cell),w.expected,w.predicted,w.explanation].map(s => `<td>${esc(s ?? '—')}</td>`).join('')}</tr>`).join('')}</table>`;
  };
  select.onchange();
}

export async function render(container,ctx) {
  const {esc} = ctx;
  const d = await ctx.data.loadStation('pcfp_comparison');
  const tabs = [['Rusinskij 12',d.ruthenian_12cell],['Rusinskij 24',d.ruthenian_24cell],['Russkij 12',d.russian_wiktionary_12cell],['Ukrainskij 12',d.ukrainian_wiktionary_12cell],['Poljskij 12',d.polish_wiktionary_12cell]];
  container.innerHTML = `<h2 class="station-header">10 · Morfologija i tjeorija informaciji</h2>
    <section class="card"><h3>Zapolnjenije kljetok paradigmy · H(cⱼ | cᵢ)</h3><div class="tabs">${tabs.map(([name,r]) => `<button class="tab" ${r ? '' : 'disabled'}>${esc(name)}</button>`).join('')}</div><div></div></section>
    <section class="card"><aside class="embarrassing-callout">Rusinskij 24 kljetki: ${esc(ctx.fmtPct(d.ruthenian_24cell.syncretism))} sinkrjetizma. Zagruzka kontroljnoj vyborki…</aside></section>`;
  const buttons = container.querySelectorAll('.tab');
  buttons.forEach((b,i) => b.onclick = () => {
    buttons.forEach(t => t.classList.toggle('tab-active', t === b));
    b.parentElement.nextElementSibling.innerHTML = entropy(tabs[i][1],esc,ctx.fmtPct);
  });
  buttons[0].click();
  const panel = container.lastElementChild;
  try { flexion(panel, await ctx.data.loadStation('flexion_eval'), ctx); }
  catch { panel.innerHTML = `<aside class="embarrassing-callout">Rusinskij 24 kljetki: ${esc(ctx.fmtPct(d.ruthenian_24cell.syncretism))} sinkrjetizma. Njet dannyh o slovoizmjenjeniji.</aside>`; }
}
