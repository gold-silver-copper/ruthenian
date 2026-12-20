// Mirror analytics/typology.rs::step; the first numeric state is terminal.
function step(state, c, verb) {
  const marked = state.endsWith("'");
  switch (state.replace(/'$/, '')) {
    case 'Naczalo':
      if (c === "'" && !marked) return "Naczalo'";
      if (!verb) return c === 'a' ? 1 : marked && c === 'j' ? 3 : 2;
      if (c !== 'j') throw Error();
      return marked ? "J'" : 'J';
    case 'J':
      if (c !== 't') throw Error();
      return marked ? "Osnova'" : 'Osnova';
    case 'Osnova': return {a:marked ? "A'" : 'A', u:'U', i:'I', e:'E'}[c] || 1;
    case 'A': return c === 'v' ? (marked ? "Av'" : 'Av') : marked ? 6 : 1;
    case 'Av': return c === 'o' ? 2 : marked ? 6 : 1;
    case 'U': return c === 'n' ? 3 : 1;
    case 'E': return c === 'j' ? 'Je' : 1;
    case 'I': case 'Je':
      if (c === '#') return 1;
      return 'aeiouy'.includes(c) ? (state === 'I' ? 4 : 5) : state;
    default: throw Error();
  }
}

function trace(r, verb, ctx) {
  const {esc} = ctx;
  const reversed = [...r.lemma.toLowerCase()].reverse().concat('#');
  const path = [{state:'Naczalo'}];
  for (const c of reversed) {
    const state = step(path.at(-1).state,c,verb);
    path.push({state,c});
    if (typeof state === 'number') break;
  }
  const width = path.length*140;
  const svg = `<svg class="svg-panel" width="100%" viewBox="0 0 ${width} 108" fill="currentColor" font-size="15" text-anchor="middle" role="img" aria-label="Pjerjehody avtomata">
    ${path.map(({state,c},i) => `<g transform="translate(${70+i*140} 58)">
      ${i ? `<path d="M-95 0H-45l-8 -5m8 5l-8 5" stroke="#efba55" stroke-width="2" fill="none"/><text x="-70" y="-10">${esc(c)}</text>` : ''}
      <rect x="-45" y="-19" width="90" height="38" rx="9" fill="${typeof state === 'number' ? '#177f7b' : '#8b2443'}" stroke="#efba55"/>
      <text fill="white" y="5">${typeof state === 'number' ? `Klass ${state}` : esc(state)}</text></g>`).join('')}</svg>`;
  const info = verb ? `1.Jed ${esc(r.non_past[0].form)}` : `${esc(ctx.genderLabel(r.gender))} · ${r.animacy === 'Animate' ? 'Oduszjevljennoje' : 'Njeoduszjevljennoje'} · osnova ${esc(r.stem)}`;
  return `<p class="mono">${esc(r.lemma)} → ${esc(reversed.join(' '))}</p>${svg}<p>${info}</p>`;
}

export async function render(container,ctx) {
  const {esc} = ctx;
  const {fst_complexity:d} = await ctx.data.loadStation('typology');
  const examples = ['Drug',"noczj'","sluga'",'nacija','dom',"pisatj'",'govoritj','njegodovatj'];
  const machines = {ruthenian_nouns:'Rusinskije imjena',russian_nouns:'Russkije imjena',ruthenian_verbs:'Rusinskije glagoly',russian_verbs:'Russkije glagoly'};
  container.innerHTML = `<h2 class="station-header">15 · Konjecznyje avtomaty v morfologiji</h2>
    <aside class="embarrassing-callout">Dlja russkogo jazyka zadany znaki klassov Zaliznjaka, a nje ljemmy. Razmjer avtomata zavisit ot sposoba zapisi.</aside>
    <section class="card"><h3>Dostizzimyje sostojanija</h3><div class="table-wrap"><table class="data-table"><tr><th>Avtomat</th><th>Klassy</th><th>Sostojanija</th><th>Pjerjehody</th></tr>
    ${Object.entries(machines).map(([k,label]) => `<tr><th>${label}</th>${['classes','states','transitions'].map(c => `<td>${esc(ctx.fmtNum(d[k][c]))}</td>`).join('')}</tr>`).join('')}</table></div><p>${esc(d.scope)}</p></section>
    <section class="card"><h3>§3.2 / §7.3 · Razbor sprava naljevo</h3><p>Apostrof otmjeczajet klass, # — ljevuju granicu. Avtomat ostanavlivajetsja pri pjervom oprjedjeljennom klassje.</p>
    <div class="pill-row">${examples.map(x => `<button class="pill">${esc(x)}</button>`).join('')}</div>
    <form class="form-row"><select class="select" aria-label="Czastj rjeczi"><option value="noun">Suszczestvitjeljnoje</option><option value="verb">Glagol</option></select><input class="input" value="Drug" aria-label="Ljemma" required><button class="btn btn-primary">Razobratj</button></form><div></div></section>`;
  const form = container.querySelector('form'), [pos, input] = form.elements;
  async function update() {
    const verb = pos.value === 'verb';
    try {
      const result = await ctx.wasm.call(verb ? 'inflect_verb' : 'inflect_noun', {lemma:input.value.trim()});
      form.nextElementSibling.innerHTML = trace(result,verb,ctx);
    } catch { form.nextElementSibling.textContent = 'Provjerjtje ljemmu i czastj rjeczi.'; }
  }
  container.querySelectorAll('.pill').forEach(b => b.onclick = () => {
    input.value = b.textContent;
    pos.value = /tj'?$/.test(input.value) ? 'verb' : 'noun';
    update();
  });
  form.onsubmit = e => { e.preventDefault(); update(); };
  pos.onchange = update;
  await update();
}
