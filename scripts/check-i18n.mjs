#!/usr/bin/env node
// Verifies that every locale file has exactly the same keys and placeholders as en.json.
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const dir = join(root, 'src', 'i18n', 'locales');
const LANGS = ['en', 'ru', 'zh', 'es', 'de', 'fr', 'pt', 'ja', 'ko', 'tr'];

function placeholders(str) {
  return [...String(str).matchAll(/\{([a-zA-Z0-9_]+)\}/g)].map((m) => m[1]).sort();
}

function sameSet(a, b) {
  return a.length === b.length && a.every((v, i) => v === b[i]);
}

const enPath = join(dir, 'en.json');
if (!existsSync(enPath)) {
  console.error('Missing en.json');
  process.exit(1);
}
const en = JSON.parse(readFileSync(enPath, 'utf8'));
const enKeys = Object.keys(en);

const extraFiles = readdirSync(dir).filter((f) => f.endsWith('.json') && !LANGS.includes(f.replace(/\.json$/, '')));
let failed = false;

if (extraFiles.length > 0) {
  console.error(`Unexpected locale files: ${extraFiles.join(', ')}`);
  failed = true;
}

for (const lang of LANGS) {
  const file = join(dir, `${lang}.json`);
  if (!existsSync(file)) {
    console.error(`[${lang}] missing file`);
    failed = true;
    continue;
  }
  let data;
  try {
    data = JSON.parse(readFileSync(file, 'utf8'));
  } catch (e) {
    console.error(`[${lang}] invalid JSON: ${e.message}`);
    failed = true;
    continue;
  }
  const keys = Object.keys(data);
  const missing = enKeys.filter((k) => !(k in data));
  const extra = keys.filter((k) => !(k in en));
  const empty = keys.filter((k) => typeof data[k] !== 'string' || data[k].trim() === '');
  const badPh = [];
  for (const k of enKeys) {
    if (typeof data[k] !== 'string') continue;
    if (!sameSet(placeholders(en[k]), placeholders(data[k]))) badPh.push(k);
  }
  const dupes = keys.filter((k, i) => keys.indexOf(k) !== i);
  const problems = missing.length + extra.length + empty.length + badPh.length + dupes.length;
  if (problems > 0) {
    failed = true;
    console.error(`[${lang}] ${keys.length} keys, ${problems} problem(s)`);
    if (missing.length) console.error(`  missing (${missing.length}): ${missing.slice(0, 20).join(', ')}${missing.length > 20 ? ' …' : ''}`);
    if (extra.length) console.error(`  extra (${extra.length}): ${extra.slice(0, 20).join(', ')}${extra.length > 20 ? ' …' : ''}`);
    if (empty.length) console.error(`  empty (${empty.length}): ${empty.slice(0, 20).join(', ')}`);
    if (badPh.length) console.error(`  placeholder mismatch (${badPh.length}): ${badPh.slice(0, 20).join(', ')}`);
    if (dupes.length) console.error(`  duplicates: ${dupes.slice(0, 20).join(', ')}`);
  } else {
    console.log(`[${lang}] ok — ${keys.length} keys`);
  }
}

if (failed) {
  console.error('\ni18n check FAILED');
  process.exit(1);
}
console.log(`\ni18n check passed for ${LANGS.length} locales (${enKeys.length} keys each)`);
