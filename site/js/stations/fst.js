// Mirror ruthenian-core/src/verb.rs::Verb::read for the trace only; WASM realizes the forms.
function verbPath(lemma, marked) {
  const stem = lemma.toLowerCase().replace(/tj'?$/,'');
  const mono = stem.match(/[aeiouy]/g)?.length === 1;
  if (stem.endsWith('ova')) return [2, 'ova → uj'];
  if (stem.endsWith('nu')) return [3, 'nu → n'];
  if (!mono && stem.endsWith('i')) return [4, 'drop i · mutate 1SG'];
  if (!mono && stem.endsWith('je')) return [5, 'drop je · mutate 1SG'];
  if (marked && stem.endsWith('a')) return [6, 'drop a · mutate'];
  return [1, 'add j'];
}

function trace(r, verb, esc) {
  const marked = r.lemma.endsWith("'");
  const [cls, op] = verb ? verbPath(r.lemma,marked) : [r.declension, `stem: ${r.stem}`];
  const ending = r.lemma.toLowerCase().replace(/'$/, '').match(verb ? /(ova|nu|je|.)tj$/ : /ja|je|.$/)?.[0];
  const choices = verb ? [1,2,3,4,5,6] : ['I','II','III'];
  const path = [`–${ending}`, marked ? 'Marked' : 'Unmarked', verb ? 'Animacy n/a' : r.animacy, `Class ${cls}`, op];
  const svg = `<svg class="svg-panel" width="100%" viewBox="0 0 850 245" fill="currentColor" font-size="15" text-anchor="middle" role="img" aria-label="Citation decision path">
    ${choices.filter(c => c !== cls).map((c,i) => {
      const offset = [-90,-55,-28,35,75][i];
      return `<g opacity=".5"><path d="M380 120 L505 ${120+offset}" fill="none" stroke="currentColor"/><text x="540" y="${125+offset}">${esc(String(c))}</text></g>`;
    }).join('')}
    <path d="M70 120H737" stroke="#c48329" stroke-width="3"/>
    ${path.map((v,i) => `<g transform="translate(${[70,220,375,540,734][i]} 120)"><rect x="${i===4?-109:-67}" y="-17" width="${i===4?218:134}" height="34" rx="8" fill="#8b2443" stroke="#efba55"/><text fill="white" y="5">${esc(v)}</text><title>${esc(v)}</title></g>`).join('')}</svg>`;
  return `${svg}<p class="mono">${esc(r.lemma)} · ${verb ? `1SG ${esc(r.non_past[0].form)}` : `${esc(r.gender)} · ${esc(r.animacy)} · stem ${esc(r.stem)}`}</p>`;
}

export async function render(container,ctx) {
  const {esc} = ctx;
  const {fst_complexity:d} = await ctx.data.loadStation('typology');
  const examples = ['Drug',"noczj'","sluga'",'nacija','dom',"pisatj'",'govoritj','njegodovatj'];
  container.innerHTML = `<h2 class="station-header">15 · Finite-state morphology</h2>
    <aside class="embarrassing-callout">Russian inputs are supplied Zaliznyak tags, not raw lemmas. Zero irregular stems in the productive classifier does not mean zero lexical memory: §13 keeps 3 closed lists — inherent perfectives, aspect partners and hidden consonants.</aside>
    <section class="card"><h3>Reachable machines</h3><div class="table-wrap"><table class="data-table"><tr><th>Machine</th><th>Classes</th><th>States</th><th>Transitions</th></tr>
    ${['ruthenian_nouns','russian_nouns','ruthenian_verbs','russian_verbs'].map(k => `<tr><th>${esc(k.replace('_',' '))}</th>${['classes','states','transitions'].map(c => `<td>${esc(String(d[k]?.[c] ?? '—'))}</td>`).join('')}</tr>`).join('')}</table></div><p>${esc(d.scope)}</p></section>
    <section class="card"><h3>§3.2 / §7.3 · Follow the classifier</h3><div class="pill-row">${examples.map(x => `<button class="pill">${esc(x)}</button>`).join('')}</div>
    <form class="form-row"><select class="select" aria-label="Part of speech"><option>noun</option><option>verb</option></select><input class="input" value="Drug" aria-label="Lemma" required><button class="btn btn-primary">Trace</button></form><div></div></section>`;
  const form = container.querySelector('form'), [pos, input] = form.elements;
  async function update() {
    const verb = pos.value === 'verb';
    try {
      const result = await ctx.wasm.call(verb ? 'inflect_verb' : 'inflect_noun', {lemma:input.value.trim()});
      form.nextElementSibling.innerHTML = trace(result,verb,esc);
    } catch (err) { form.nextElementSibling.textContent = err.message; }
  }
  container.querySelectorAll('.pill').forEach((b,i) => b.onclick = () => {
    input.value = examples[i];
    pos.value = /tj'?$/.test(input.value) ? 'verb' : 'noun';
    update();
  });
  form.onsubmit = e => { e.preventDefault(); update(); };
  pos.onchange = update;
  await update();
}
