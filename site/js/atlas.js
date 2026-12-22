// Slovnik — Zero-dependency obsidian/gold SVG atlas renderers.
// 1. Etymological derivation tree for S1/S2 articles.
// 2. Slavic colexification constellation for Prilozzenije:Sravnjenije.

import { articleHash } from './data.js';
import { t } from './strings.js';

const f1 = (n) => Number(n).toFixed(1);
const clip = (s, max) => {
  const v = String(s ?? '').trim();
  return v.length > max ? `${v.slice(0, max - 1)}…` : v;
};

const arrowR = (x, y, s) =>
  `<path d="M ${f1(x - 5)} ${f1(y - 3)} L ${f1(x)} ${f1(y)} L ${f1(x - 5)} ${f1(y + 3)}" fill="none" stroke="${s}" stroke-width="1.2"/>`;
const arrowD = (x, y, s) =>
  `<path d="M ${f1(x - 3)} ${f1(y - 5)} L ${f1(x)} ${f1(y)} L ${f1(x + 3)} ${f1(y - 5)}" fill="none" stroke="${s}" stroke-width="1.2"/>`;

function taggedBox(x, y, w, h, tag, label, border, tagCol, textCol, href, title, esc) {
  const ty = f1(y + h / 2 + 3.5);
  const body = `<rect x="${f1(x)}" y="${f1(y)}" width="${f1(w)}" height="${f1(h)}" rx="0" fill="#0e0d0c" stroke="${border}" stroke-width="1"/>`
    + `<text x="${f1(x + 8)}" y="${ty}" fill="${tagCol}" font-size="9">${esc(tag)}</text>`
    + `<line x1="${f1(x + 35)}" y1="${f1(y + 5)}" x2="${f1(x + 35)}" y2="${f1(y + h - 5)}" stroke="#3d3b38" stroke-width="0.75"/>`
    + `<text x="${f1(x + 42)}" y="${ty}" fill="${textCol}" font-size="10.5">${esc(label)}</text>`;
  const tip = title ? `<title>${esc(title)}</title>` : '';
  return href ? `<a href="${href}">${tip}${body}</a>` : `<g>${tip}${body}</g>`;
}

// The attested sister forms of an entry; a form the sound laws only predict is
// starred, as reconstructions are.
export function sisterForms(attested, derived) {
  const predicted = { ru: derived?.russian, uk: derived?.ukrainian, pl: derived?.polish };
  return ['orv', 'zle-ort', 'ru', 'uk', 'be', 'pl', 'cu']
    .map((lang) => [lang, attested?.[lang] || (predicted[lang] && `*${predicted[lang]}`)])
    .filter(([, form]) => form);
}

export function renderEtymTreeSvg(entry, reflex, derived, esc) {
  if (!entry?.word) return '';
  const p = entry.provenance || {};
  const word = String(entry.word).trim();
  const rawProto = p.source_etymon ? String(p.source_etymon).replace(/ \(\d+\)$/, '').trim() : '';
  const proto = rawProto.startsWith('*') ? rawProto : '';

  const ancestors = [];
  if (p.pie_root) ancestors.push({ tag: 'PIE', raw: String(p.pie_root).trim(), href: '' });
  if (p.pbs_etymon) ancestors.push({ tag: 'PBS', raw: String(p.pbs_etymon).trim(), href: '' });
  if (proto) ancestors.push({ tag: 'PSL', raw: proto, href: articleHash(proto) });

  const branches = [];
  const ocs = p.ocs_doublet || reflex?.doublet?.learned || '';
  if (ocs) {
    branches.push({ k: 1, tag: 'S1a', raw: String(ocs).trim(), href: articleHash(ocs), col: '#b87333', tCol: '#e8e2d2', h: 30 });
  } else if (p.doublet_of) {
    const dbl = String(p.doublet_of).trim();
    branches.push({ k: 1, tag: 'S1', raw: dbl, href: articleHash(dbl), col: '#b87333', tCol: '#e8e2d2', h: 30 });
  }

  const cogRows = sisterForms(p.reflexes, reflex)
    .filter(([lang]) => ['ru', 'uk', 'be', 'pl'].includes(lang))
    .map(([lang, form]) => [lang.toUpperCase(), form]);
  if (cogRows.length) branches.push({ k: 2, rows: cogRows, col: '#3d3b38', h: 10 + cogRows.length * 14 });

  const seen = new Set([word.toLowerCase()]);
  for (const raw of Array.isArray(derived) ? derived : []) {
    const dw = String(raw || '').trim();
    const low = dw.toLowerCase();
    if (!dw || low.includes(' ') || low.includes('-') || seen.has(low)) continue;
    seen.add(low);
    branches.push({ k: 1, tag: 'S2', raw: dw, href: articleHash(dw), col: '#3d3b38', tCol: '#d6d0c4', h: 26 });
    if (seen.size >= 5) break;
  }

  if (!ancestors.length && !branches.length) return '';

  const PAD = 18, ANC_H = 30, ANC_GAP = 18, BR_GAP = 10, FOCAL_H = 44;
  const leftH = ancestors.length ? ancestors.length * ANC_H + (ancestors.length - 1) * ANC_GAP : 0;
  const rightH = branches.length ? branches.reduce((s, b) => s + b.h, 0) + (branches.length - 1) * BR_GAP : 0;
  const H = Math.max(100, Math.max(leftH, rightH, FOCAL_H) + PAD * 2);
  const midY = H / 2;
  const LX = 16, LW = 172, CX = 244, CW = 152, RX = 440, RW = 184, LBUS = 216, RBUS = 418;

  const parts = [`<rect x="0" y="0" width="640" height="${H}" rx="0" fill="#050404"/>`];

  if (ancestors.length) {
    let ay = (H - leftH) / 2;
    let lastCy = midY;
    const midLx = LX + LW / 2;
    for (let i = 0; i < ancestors.length; i += 1) {
      const a = ancestors[i];
      if (i > 0) {
        parts.push(`<line x1="${f1(midLx)}" y1="${f1(ay - ANC_GAP)}" x2="${f1(midLx)}" y2="${f1(ay)}" stroke="#3d3b38" stroke-width="1.2"/>`);
        parts.push(arrowD(midLx, ay, '#3d3b38'));
      }
      parts.push(taggedBox(LX, ay, LW, ANC_H, a.tag, clip(a.raw, 17), '#3d3b38', '#786e62', a.href ? '#e8e2d2' : '#b8b0a0', a.href, `${a.tag}: ${a.raw}`, esc));
      lastCy = ay + ANC_H / 2;
      ay += ANC_H + ANC_GAP;
    }
    parts.push(`<path d="M ${LX + LW} ${f1(lastCy)} H ${LBUS} V ${f1(midY)} H ${CX}" fill="none" stroke="#3d3b38" stroke-width="1.2"/>`);
    parts.push(arrowR(CX, midY, '#cfb53b'));
  }

  const focalTag = p.layer_short || p.layer || 'S1';
  const fy = midY - FOCAL_H / 2;
  parts.push(
    `<g><title>${esc(word)}</title>`
    + `<rect x="${CX}" y="${f1(fy)}" width="${CW}" height="${FOCAL_H}" rx="0" fill="#151311" stroke="#cfb53b" stroke-width="1.5"/>`
    + `<text x="${f1(CX + CW / 2)}" y="${f1(fy + 14)}" text-anchor="middle" fill="#cfb53b" font-size="8.5">${esc(focalTag)}</text>`
    + `<text x="${f1(CX + CW / 2)}" y="${f1(fy + 32)}" text-anchor="middle" fill="#e8e2d2" font-size="13" font-weight="700">${esc(clip(word, 16))}</text></g>`,
  );

  if (branches.length) {
    let by = (H - rightH) / 2;
    for (const b of branches) {
      const bCy = by + b.h / 2;
      const edge = b.col === '#b87333' ? '#b87333' : '#3d3b38';
      parts.push(`<path d="M ${CX + CW} ${f1(midY)} H ${RBUS} V ${f1(bCy)} H ${RX}" fill="none" stroke="${edge}" stroke-width="1.2"/>`);
      parts.push(arrowR(RX, bCy, edge));
      if (b.k === 1) {
        const tagCol = b.col === '#b87333' ? '#b87333' : '#d6d0c4';
        parts.push(taggedBox(RX, by, RW, b.h, b.tag, clip(b.raw, 19), b.col, tagCol, b.tCol, b.href, `${b.tag}: ${b.raw}`, esc));
      } else {
        const rowsSvg = b.rows.map(([code, val], idx) => {
          const ry = f1(by + 15 + idx * 14);
          return `<text x="${RX + 8}" y="${ry}" fill="#786e62" font-size="9">${esc(code)}</text>`
            + `<text x="${RX + 34}" y="${ry}" fill="#b8b0a0" font-size="10">${esc(clip(val, 21))}</text>`;
        }).join('');
        parts.push(`<g><rect x="${RX}" y="${f1(by)}" width="${RW}" height="${b.h}" rx="0" fill="#0e0d0c" stroke="#3d3b38" stroke-width="1"/>${rowsSvg}</g>`);
      }
      by += b.h + BR_GAP;
    }
  }

  return `<div class="svg-frame"><svg viewBox="0 0 640 ${H}" width="640" height="${H}" role="img" aria-label="${esc(word)}" font-family="'JetBrains Mono', ui-monospace, monospace">${parts.join('')}</svg></div>`;
}
