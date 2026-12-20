const cases = ['Nominative', 'Vocative', 'Accusative', 'Genitive', 'Ablative', 'Dative', 'Instrumental', 'Locative'];
const numbers = ['Singular', 'Dual', 'Plural'];
const genders = ['Masculine', 'Feminine', 'Neuter'];
const persons = ['First', 'Second', 'Third'];
const names = {
  Nominative: 'Imjenitjeljnyj', Vocative: 'Zvatjeljnyj', Accusative: 'Vinitjeljnyj', Genitive: 'Roditjeljnyj',
  Ablative: 'Otlozznyj', Dative: 'Datjeljnyj', Instrumental: 'Tvoritjeljnyj', Locative: 'Mistnyj',
  Singular: 'Jedinstvjennoje', Dual: 'Dvojstvjennoje', Plural: 'Mnozzestvjennoje',
  Masculine: 'Muzzskoj', Feminine: 'Zzjenskij', Neuter: 'Srjednij',
  First: '1', Second: '2', Third: '3', Animate: 'Oduszjevljjennyj', Inanimate: 'Njeoduszjevljjennyj',
  noun: 'Suszczestvitjeljnoje', adj: 'Prilagatjeljnoje', verb: 'Glagol', pronoun: 'Mjestoimjenije', numeral: 'Czislitjeljnoje',
  personal: 'Licznoje', clitic: 'Klitika', reflexive: 'Vozvratnoje', clitic_reflexive: 'Vozvratnaja klitika',
  this: 'Sjej', that: 'Tot', who: 'Kto', what: 'Czto', relative: 'Otnositjeljnoje',
};
const presets = {
  noun: ['dom', 'Drug', 'drug', "noczj'", 'noczj', "sluga'", 'zzena', 'okno', 'polje', 'konj', 'zjemlja'],
  adj: ['dobryj', 'novyj', 'svjetlyj', 'sladkij'],
  verb: ["pisatj'", 'pisatj', 'czitatj', 'bytj', 'idti'],
  pronoun: ['personal', 'clitic', 'reflexive', 'clitic_reflexive', 'this', 'that', 'who', 'what', 'relative'],
  numeral: ['1', '2', '3', '4', '5', '11', '21', '100'],
};

function grid(ctx, data, rows = cases, field = 'case', cols = numbers, col = 'number') {
  const label = k => ctx.ui?.cases?.[k] || ctx.ui?.numbers?.[k] || ctx.ui?.genders?.[k] || names[k];
  const title = { case: 'Padjezz', gender: 'Rod', person: 'Lico' }[field];
  return `<div class="table-wrap"><table class="data-table">
    <thead><tr><th>${title}</th>${cols.map(c => `<th>${label(c)}</th>`).join('')}</tr></thead>
    <tbody>${rows.map(r => `<tr class="${['Vocative', 'Ablative'].includes(r) ? 'row-highlight' : ''}">
      <th>${label(r)}</th>${cols.map(c => {
        const cell = data.find(d => d[field] === r && d[col] === c);
        return `<td class="mono">${ctx.esc(cell?.form || '—')}</td>`;
      }).join('')}</tr>`).join('')}</tbody></table></div>`;
}

// One renderer for the live lab and the dictionary's entry cards.
export async function paradigm(ctx, pos, lemma, options = {}) {
  if (pos === 'adjective') pos = 'adj';
  if (!presets[pos]) return '';
  const { esc } = ctx;
  const payload = pos === 'pronoun' ? options : pos === 'numeral' ? { value: Number(lemma) } : { lemma };
  const d = await ctx.wasm.call(`inflect_${pos}`, payload);
  const animacy = options.animacy || 'Inanimate';
  if (pos === 'noun') {
    return `<p>${names[d.gender]} · ${names[d.animacy]} · Sklonjenije ${esc(d.declension)}</p>${grid(ctx, d.paradigm)}`;
  }
  if (pos === 'adj') {
    const style = options.style || 'long';
    const cells = d[style].filter(c => c.animacy === animacy);
    return `<p>${style === 'long' ? 'Polnaja' : 'Kratkaja'} forma · ${names[animacy]}</p>
      <p>Sravnitjeljnaja stjepjenj: <b>${esc(d.comparative)}</b> · Prjevoshodnaja stjepjenj: <b>${esc(d.superlative)}</b></p>
      ${genders.map(g => `<h3>${names[g]}</h3>${grid(ctx, cells.filter(c => c.gender === g))}`).join('')}`;
  }
  if (pos === 'verb') {
    return `<h3>Njeproszejedszeje vrjemja</h3>${grid(ctx, d.non_past, persons, 'person')}
      <h3>Proszejedszeje vrjemja · l-priczastije</h3>${grid(ctx, d.l_participle, genders, 'gender')}
      <h3>Povjelitjeljnoje naklonjenije</h3>${grid(ctx, d.imperative, persons, 'person')}`;
  }
  if (pos === 'numeral') {
    return `<p>${esc(d.cardinal)} · ${esc(d.ordinal)}</p>${grid(ctx, d.paradigm.filter(c => c.animacy === animacy), cases, 'case', genders, 'gender')}`;
  }
  return grid(ctx, d.paradigm.map(c => ({ ...c, number: d.number })).filter(c => !c.animacy || c.animacy === animacy), cases, 'case', [d.number]);
}

export async function render(container, ctx) {
  const { esc } = ctx;
  const meta = ctx.stationMeta('morphology');
  container.innerHTML = `
    <header class="station-header"><h1>${meta.num} · ${esc(meta.title)}</h1><p class="station-subtitle">${esc(meta.subtitle)}</p></header>
    <section class="card">
      <div class="tabs" id="morph-pos-tabs">${Object.keys(presets).map(p => `<button class="tab" data-pos="${p}">${names[p]}</button>`).join('')}</div>
      <div id="morph-controls"></div><div id="morph-output"></div>
    </section>
    <section class="card"><h2>Razbor formy</h2>
      <div class="form-row"><input class="input mono" id="analyze-input" aria-label="Forma slova" value="doma">
      <button class="btn btn-primary" id="analyze-run">Razobratj</button></div><div id="analyze-output" class="table-wrap"></div></section>`;
  const tabs = container.querySelector('#morph-pos-tabs');
  const controls = container.querySelector('#morph-controls');
  const output = container.querySelector('#morph-output');
  const select = (id, items, label) => `<select class="select" id="${id}" aria-label="${label}">${items.map(k => `<option value="${k}">${names[k]}</option>`).join('')}</select>`;
  function choose(pos, initial) {
    for (const t of tabs.children) t.classList.toggle('tab-active', t.dataset.pos === pos);
    controls.innerHTML = `
      ${pos !== 'pronoun' ? `<div class="pill-row" id="${pos}-presets">${presets[pos].map(p => `<button class="pill">${esc(p)}</button>`).join('')}</div>` : ''}
      <div class="form-row">
        ${pos === 'pronoun' ? select('m-pron-kind', presets.pronoun, 'Vid') + select('m-pron-person', persons, 'Lico') + select('m-pron-number', numbers, 'Czislo') + select('m-pron-gender', genders, 'Rod') :
          `<input id="m-${pos}-input" aria-label="Slovarnaja forma" class="input mono" value="${esc(initial || presets[pos][0])}">`}
        ${pos === 'adj' ? '<select id="m-adj-style" class="select" aria-label="Forma"><option value="long">Polnaja forma</option><option value="short">Kratkaja forma</option></select>' : ''}
        ${['adj', 'pronoun', 'numeral'].includes(pos) ? select(`m-${pos}-anim`, ['Inanimate', 'Animate'], 'Oduszjevljennostj') : ''}
        <button class="btn btn-primary" id="m-run">Izmjenitj</button>
      </div>`;
    const input = controls.querySelector('input');
    async function run() {
      const lemma = input?.value.trim();
      if (input && !(pos === 'numeral' ? /^\d{1,9}$/ : /^[a-pr-vyz']+$/i).test(lemma)) {
        output.textContent = 'Provjerjtje napisanije.';
        return;
      }
      const value = id => controls.querySelector(`#m-${id}`)?.value;
      try {
        output.innerHTML = await paradigm(ctx, pos, lemma, {
          kind: value('pron-kind'), person: value('pron-person'), gender: value('pron-gender'),
          number: value('pron-number'), animacy: value(`${pos}-anim`), style: value('adj-style'),
        });
      } catch {
        output.textContent = 'Nje udalosj postrojitj paradigmu.';
      }
    }
    controls.onclick = e => {
      if (e.target.matches('.pill')) input.value = e.target.textContent;
      if (e.target.matches('button')) run();
    };
    controls.oninput = run;
    run();
  }
  tabs.onclick = e => { if (e.target.dataset.pos) choose(e.target.dataset.pos); };
  choose(/tj'?$/.test(ctx.param) ? 'verb' : /[yi]j$/.test(ctx.param) ? 'adj' : 'noun', ctx.param);
  const surface = container.querySelector('#analyze-input');
  const result = container.querySelector('#analyze-output');
  container.querySelector('#analyze-run').onclick = async () => {
    try {
      const readings = await ctx.wasm.call('analyze_form', { surface: surface.value.trim() });
      result.innerHTML = `<table class="data-table"><thead><tr><th>Slovo</th><th>Czastj rjeczi</th><th>Forma</th></tr></thead>
        <tbody>${readings.map(r => `<tr><td>${esc(r.lemma)}</td><td>${esc(ctx.ui?.pos?.[r.pos] || names[r.pos] || 'Slovo')}</td>
        <td>${[r.case, r.gender, r.number, r.person, r.animacy].map(k => names[k]).filter(Boolean).join(' · ')}</td></tr>`).join('')}</tbody></table>`;
    } catch {
      result.textContent = 'Nje udalosj razobratj formu.';
    }
  };
}
