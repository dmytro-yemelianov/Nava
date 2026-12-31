// node --test web/play/windows.test.mjs  (needs web/pkg: scripts/build-web.sh)
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { setup } from './flows.mjs';

await setup('en');
const { state } = await import('./state.js');
const { STR } = await import('./strings.js');
const { queueWindows } = await import('./windows.js');

test('a window of a turn asks for a key once on each page', () => {
  state.session = { moreLabel: () => '--More--' };
  queueWindows([Array(30).fill('line')], [[]], []);
  const pages = [state.overlay, ...state.overlayRest];
  assert.equal(pages.length, 2);
  for (const page of pages) assert.equal(page.filter((l) => l === STR.anyKey).length, 1);
});

test('who queues windows gives their lines, not pages', () => {
  const play = readFileSync(new URL('./play.js', import.meta.url), 'utf8');
  assert.doesNotMatch(play, /queueWindows\(\[pagesOf/);
});
