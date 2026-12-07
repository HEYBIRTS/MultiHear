// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
import { readdir, readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';

const directory = new URL('../src/locales/', import.meta.url);
const catalog = async name => JSON.parse(await readFile(new URL(name, directory), 'utf8'));
const english = await catalog('en.json');
const placeholders = text => [...text.matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();

for (const file of (await readdir(directory)).filter(file => file.endsWith('.json'))) {
  const messages = await catalog(file);
  assert.deepEqual(Object.keys(messages).sort(), Object.keys(english).sort(), file);
  for (const [key, value] of Object.entries(messages)) {
    assert(typeof value === 'string' && value.trim(), `${file} has an empty translation for ${key}`);
    assert.deepEqual(placeholders(value), placeholders(english[key]), `${file} has different placeholders for ${key}`);
  }
}
console.log('Translation keys and placeholders match.');
