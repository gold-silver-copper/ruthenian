const examples = ['ta dobraja kniga', '*ta dobra kniga', '*iz domogo', 'iz doma', 'ta dobraja knizi jesta', '*dva doma jesut', '*u njego', 'dobrjejszij brata'];

export async function render(container, ctx) {
  const { esc } = ctx;
  const select = (name, options) => `<label>${name} <select class="select" name="${name}">${options.split(' ').map(o => `<option>${esc(o)}</option>`).join('')}</select></label>`;
  container.innerHTML = `<h2 class="station-header">08 · Syntax &amp; clitics</h2>
    <aside class="embarrassing-callout">0 dictionary lookups per check. The open-class analyzer guesses stems; a clean result is not proof of grammaticality.</aside>
    <section class="card"><h3>Agreement &amp; §9.2 government</h3>
    <div class="pill-row">${examples.map(x => `<button class="pill">${esc(x)}</button>`).join('')}</div>
    <form class="form-row"><input class="input" name="sentence" aria-label="Sentence" value="ta dobraja kniga" required><button class="btn">Check</button></form><div aria-live="polite"></div></section>
    <section class="card"><h3>Wackernagel · second position</h3>
    <form class="form-row"><label>Clause <input class="input" name="clause" value="ta dobraja kniga lezzit" required></label>
    <label>Clitics <input class="input" name="clitics" value="sja go mi by li"></label><button class="btn">Place</button></form><div></div>
    <p>1 question (li) → 2 particle (by) → 3 dative (mi) → 4 accusative (go) → 5 reflexive (sja)</p></section>
    <section class="card"><h3>Generate · Leipzig glosses</h3><form class="form-row">
    <label>Seed <input class="input" type="number" name="seed" min="0" max="9007199254740991" value="7" required></label>
    ${select('case','nom voc acc gen abl dat ins loc')}${select('number','sg du pl')}${select('tense','present past pluperfect future conditional')}
    ${['question','definite','negation'].map(k => `<label><input type="checkbox" name="${k}">${k}</label>`).join('')}
    <button class="btn btn-primary">Generate</button></form><div></div></section>`;
  const [check, place, generate] = container.querySelectorAll('form');
  const diagnostics = ({tokens, issues}) => `<p class="mono">${tokens.map((t,i) => issues.some(x => x.index === i) ? `<mark>${esc(t)}</mark>` : esc(t)).join(' ')}</p>` +
    (issues.map(x => `<p class="error-box">#${Number(x.index) + 1} · ${esc(x.code)} — ${esc(x.message)}</p>`).join('') || '<b style="color:#29ad83">✓ No issue detected</b>');
  function bind(form, run) {
    let version = 0;
    async function update() {
      const id = ++version;
      try {
        const html = await run(Object.fromEntries(new FormData(form)));
        if (id === version) form.nextElementSibling.innerHTML = html;
      } catch (err) {
        if (id === version) form.nextElementSibling.textContent = err.message;
      }
    }
    form.onsubmit = e => { e.preventDefault(); update(); };
    form.onchange = update;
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
      return `<b>After ${Number(r.position)} token(s): ${esc(r.cluster.join(' · '))}</b>` + diagnostics(r);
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
        note = '<p>Experimental insertion of nje before the verb. English below the gloss is the affirmative base; object case is not rewritten.</p>' + diagnostics(await ctx.wasm.call('syntax_check', {sentence:r.tokens.join(' ')}));
      }
      return `<div class="gloss-table">${r.tokens.map((t,i) => `<div class="gloss-col"><b>${esc(t)}</b><span>${esc(r.morphemes[i])}</span><small>${esc(r.glosses[i])}</small></div>`).join('')}</div><p>${esc(r.english)}</p>${note}`;
    })
  ]);
}
