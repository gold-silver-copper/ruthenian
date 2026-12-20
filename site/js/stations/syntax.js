const examples = ['ta dobraja kniga', '*ta dobra kniga', '*iz domogo', 'iz doma', 'ta dobraja knizi jesta', '*dva doma jesut', '*u njego', 'dobrjejszij brata'];

const cases = {nom:'Nominative', voc:'Vocative', acc:'Accusative', gen:'Genitive', abl:'Ablative', dat:'Dative', ins:'Instrumental', loc:'Locative'};
const numbers = {sg:'Singular', du:'Dual', pl:'Plural'};
const tenses = {present:'Nastojaszczeje', past:'Proszjedszeje', pluperfect:'Davnoproszjedszeje', future:'Buduszczeje', conditional:'Uslovnoje'};
const glosses = {
  house:'dom', book:'kniga', friend:'drug', two:'dva', good:'dobryj', be:'bytj', read:'czitatj',
  without:'bjez', from:'iz', with:'s', about:'o', Q:'Vopr', COND:'Usl', NEG:'Otr',
  M:'M', F:'Zz', DEF:'Opr', INDF:'Njeopr', PRS:'Nast', FUT:'Bud', LPTCP:'Pricz.l', INF:'Inf',
  NOM:'Im', VOC:'Zv', ACC:'Vin', GEN:'Rod', ABL:'Otl', DAT:'Dat', INS:'Tv', LOC:'Mist', SG:'Jed', DU:'Dv', PL:'Mn',
};
const explanations = {
  host:'Klitikje nuzzno udarnoje slovo.', clitic:'Njeizvjestnaja klitika.',
  pronoun:'Ubjerite n- poslje prjedloga.', order:'Porjadok: li, by, datjeljnyj, vinitjeljnyj, sja.',
  verb:'Soglasujte glagol s podlezzaszczim v licje i czislje.', dual:'Poslje dva nuzzno dvojstvjennoje czislo u imjeni i oprjedjeljenij.',
};
function explain({code, message}, ctx) {
  const required = Object.values(cases).filter(c => message.includes(c)).map(ctx.caseLabel);
  switch (code) {
    case 'numeral': return `Poslje czislitjeljnogo: ${required.join(' ili ')} · ${ctx.numLabel('Plural')}.`;
    case 'government': return required.length ? `Prjedlog trjebujet: ${required.join(' ili ')}.` : 'Poslje prjedloga njet dopolnjenija.';
    case 'position': return message.startsWith('Keep') ? 'Nje razdjeljajte klitiki.' : 'Postavjtje klitiki poslje pjervoj udarnoj gruppy.';
    case 'negation': return message.startsWith('Negative') ? 'Pri otricatjeljnom mistoimjeniji nuzzno nje pjerjed glagolom.' : 'Pri otricaniji dopolnjenije stoit v roditjeljnom padjezze.';
    case 'agreement': case 'definiteness': return 'Soglasujte rod, czislo, padjezz i oprjedjeljennostj. Poslje ukazatjeljnogo mistoimjenija nuzzna polnaja forma prilagatjeljnogo.';
    default: return explanations[code] || 'Oszibka v prjedlozzeniji.';
  }
}

export async function render(container, ctx) {
  const { esc } = ctx;
  const select = (name, label, options, format = v => v) => `<label>${label} <select class="select" name="${name}">${Object.entries(options).map(([k,v]) => `<option value="${k}">${esc(format(v))}</option>`).join('')}</select></label>`;
  container.innerHTML = `<h2 class="station-header">08 · Sintaksis i klitiki</h2>
    <aside class="embarrassing-callout">Razbor idjet bjez slovnika. Osnovy slov oprjedjeljajutsja priblizzitjeljno. Otsutstvije oszibok nje dokazyvajet praviljnosti prjedlozzenija.</aside>
    <section class="card"><h3>Soglasovanije i upravljenije · §9.2</h3>
    <div class="pill-row">${examples.map(x => `<button class="pill">${esc(x)}</button>`).join('')}</div>
    <form class="form-row"><input class="input" name="sentence" aria-label="Prjedlozzenije" value="ta dobraja kniga" required><button class="btn">Provjeritj</button></form><div aria-live="polite"></div></section>
    <section class="card"><h3>Klitiki na vtorom mistje</h3>
    <form class="form-row"><label>Prjedlozzenije <input class="input" name="clause" value="ta dobraja kniga lezzit" required></label>
    <label>Klitiki <input class="input" name="clitics" value="sja go mi by li"></label><button class="btn">Rasstavitj</button></form><div></div>
    <p>1 vopros (li) → 2 czastica (by) → 3 datjeljnyj (mi) → 4 vinitjeljnyj (go) → 5 vozvratnaja czastica (sja)</p></section>
    <section class="card"><h3>Prjedlozzenije i podstrocznyj razbor</h3><form class="form-row">
    <label>Naczaljnoje czislo <input class="input" type="number" name="seed" min="0" max="9007199254740991" value="7" required></label>
    ${select('case','Padjezz',cases,ctx.caseLabel)}${select('number','Czislo',numbers,ctx.numLabel)}${select('tense','Vrjemja',tenses)}
    ${Object.entries({question:'Vopros', definite:'Oprjedjeljennostj', negation:'Otricanije'}).map(([k,v]) => `<label><input type="checkbox" name="${k}">${v}</label>`).join('')}
    <button class="btn btn-primary">Sostavitj</button></form><div></div></section>`;
  const [check, place, generate] = container.querySelectorAll('form');
  const diagnostics = ({tokens, issues}) => `<p class="mono">${tokens.map((t,i) => issues.some(x => x.index === i) ? `<mark>${esc(t)}</mark>` : esc(t)).join(' ')}</p>` +
    (issues.map(x => `<p class="error-box">#${Number(x.index) + 1} · ${esc(explain(x,ctx))}</p>`).join('') || '<b style="color:#29ad83">✓ Oszibok nje najdjeno.</b>');
  function bind(form, run) {
    let version = 0;
    async function update() {
      const id = ++version;
      try {
        const req = Object.fromEntries(new FormData(form));
        if (Object.values(req).some(v => /[qwx]|[^\x20-\x7e]/i.test(v))) throw Error();
        const html = await run(req);
        if (id === version) form.nextElementSibling.innerHTML = html;
      } catch {
        if (id === version) form.nextElementSibling.textContent = 'Nje udalosj razobratj tjekst. Provjerjtje napisanije.';
      }
    }
    form.onsubmit = e => { e.preventDefault(); update(); };
    form.oninput = update;
    return update();
  }
  container.querySelectorAll('.pill').forEach((b,i) => b.onclick = () => {
    check.elements.sentence.value = examples[i].replace(/^\*/, '');
    check.requestSubmit();
  });
  await Promise.all([
    bind(check, async req => diagnostics(await ctx.wasm.call('syntax_check', req))),
    bind(place, async req => {
      const r = await ctx.wasm.call('clitic_place', req);
      return `<b>Poslje slova № ${Number(r.position)}: ${esc(r.cluster.join(' · '))}</b>` + diagnostics(r);
    }),
    bind(generate, async ({seed, question, definite, negation, ...spec}) => {
      const r = await ctx.wasm.call('generate_sentence', {seed: Number(seed), spec: {...spec, question: !!question, definite: !!definite}});
      let note = '';
      // SentenceSpec has no negative flag. Keep the original translation and check the intervention separately.
      if (negation) {
        const i = r.glosses.findIndex(g => /^(be|read)\b/.test(g));
        if (i < 0) throw Error('No verbal host for negation.');
        r.tokens.splice(i, 0, 'nje');
        r.morphemes.splice(i, 0, 'nje');
        r.glosses.splice(i, 0, 'NEG');
        note = '<p>Dodano nje pjerjed glagolom. Padjezz dopolnjenija nje izmjenjon.</p>' + diagnostics(await ctx.wasm.call('syntax_check', {sentence:r.tokens.join(' ')}));
      }
      return `<div class="gloss-table">${r.tokens.map((t,i) => `<div class="gloss-col"><b>${esc(t)}</b><span>${esc(r.morphemes[i])}</span><small>${esc(r.glosses[i].replace(/[a-z]+/gi, tag => glosses[tag] || '—'))}</small></div>`).join('')}</div>${note}`;
    })
  ]);
}
