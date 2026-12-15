// Check the live page in headless Chrome (WebGPU) through the DevTools
// protocol: each scene draws with no error and its timing line counts
// frames; keys do what the page says; a screenshot of each scene.
//   node scripts/check-pages.mjs CHROME URL OUT_DIR
// URL is the page (served from localhost: WebGPU needs a secure page).
import { spawn } from 'node:child_process';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [chrome, url, out] = process.argv.slice(2);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const profile = mkdtempSync(join(tmpdir(), 'check-pages-'));
const browser = spawn(chrome, [
  '--headless=new', '--enable-unsafe-webgpu', '--remote-debugging-port=0',
  `--user-data-dir=${profile}`, '--window-size=1280,900', 'about:blank',
], { stdio: ['ignore', 'ignore', 'pipe'] });

// the DevTools address Chrome prints on its standard error
const endpoint = await new Promise((resolve, reject) => {
  let text = '';
  browser.stderr.on('data', (d) => {
    text += d;
    const m = text.match(/ws:\/\/\S+/);
    if (m) resolve(m[0]);
  });
  setTimeout(() => reject(new Error('Chrome gave no DevTools address')), 15000);
});
const targets = await (await fetch(endpoint.replace('ws://', 'http://').replace(/\/devtools.*/, '/json'))).json();
const ws = new WebSocket(targets.find((t) => t.type === 'page').webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener('open', r));
let next = 0;
const waiting = new Map();
const logs = [];
ws.addEventListener('message', (m) => {
  const msg = JSON.parse(m.data);
  if (msg.id && waiting.has(msg.id)) waiting.get(msg.id)(msg);
  if (msg.method === 'Runtime.consoleAPICalled' || msg.method === 'Runtime.exceptionThrown') logs.push(JSON.stringify(msg.params).slice(0, 400));
});
const send = (method, params = {}) => new Promise((resolve, reject) => {
  const id = ++next;
  waiting.set(id, (msg) => (msg.error ? reject(new Error(`${method}: ${msg.error.message}`)) : resolve(msg.result)));
  ws.send(JSON.stringify({ id, method, params }));
});
const text = async (id) => (await send('Runtime.evaluate', { expression: `document.getElementById('${id}')?.textContent ?? ''`, returnByValue: true })).result.value;
const shoot = async (name) => {
  const { data } = await send('Page.captureScreenshot', { format: 'png' });
  writeFileSync(join(out, `${name}.png`), Buffer.from(data, 'base64'));
};
const press = async (code, key, ms = 60) => {
  await send('Input.dispatchKeyEvent', { type: 'keyDown', code, key });
  await sleep(ms);
  await send('Input.dispatchKeyEvent', { type: 'keyUp', code, key });
};

const failures = [];
const expect = (ok, what) => { if (!ok) failures.push(what); console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`); };

await send('Page.enable');
await send('Runtime.enable');
await send('Page.navigate', { url: `${url}#triangle` });
await sleep(4000);
for (const scene of ['triangle', 'cube', 'walk', 'maze', 'instancing', 'rooms']) {
  await send('Runtime.evaluate', { expression: `document.getElementById('${scene}').click()` });
  await sleep(scene === 'rooms' ? 4000 : 2500);
  const [banner, stat, err] = [await text('banner'), await text('stat'), await text('err')];
  expect(err === '', `${scene}: no error (${err})`);
  expect(banner.startsWith(`${scene} on webgpu`), `${scene}: the banner (${banner})`);
  expect(/fps/.test(stat), `${scene}: a timing line (${stat})`);
  console.log(`     ${stat}`);
  await shoot(scene);
}
// the rooms' keys: the line under the canvas says what changed
for (const [code, key, says] of [['Digit4', '4', '1024 moving lights'], ['KeyH', 'h', 'shadows off'], ['KeyF', 'f', 'unfinished']]) {
  await press(code, key);
  await sleep(300);
  expect((await text('said')) === says, `rooms: ${key} says "${says}"`);
}
await sleep(2000);
console.log(`     ${await text('stat')}`);
await shoot('rooms-1024-unfinished');
for (const [code, key] of [['KeyH', 'h'], ['KeyF', 'f'], ['Digit2', '2']]) await press(code, key);
// walking: W held moves the view
await press('KeyW', 'w', 1200);
await sleep(500);
await shoot('rooms-walked');
// looking: dragging on the canvas turns the view (headless Chrome
// refuses pointer lock, so a click's grab is not checked here)
const box = (await send('Runtime.evaluate', { expression: "JSON.stringify(document.getElementById('view').getBoundingClientRect())", returnByValue: true })).result.value;
const { x, y, width, height } = JSON.parse(box);
const [cx, cy] = [x + width / 2, y + height / 2];
await shoot('rooms-before-looking');
await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: cx, y: cy, button: 'left', buttons: 1, clickCount: 1 });
for (let i = 1; i <= 20; i++) { await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: cx - 15 * i, y: cy, button: 'left', buttons: 1 }); await sleep(16); }
await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: cx - 300, y: cy, button: 'left', buttons: 0, clickCount: 1 });
await sleep(500);
// the lights move too, so compare rooms-before-looking and rooms-looked by eye
await shoot('rooms-looked');
await press('Escape', 'Escape');
await send('Runtime.evaluate', { expression: "document.exitPointerLock()" });
await send('Runtime.evaluate', { expression: "document.getElementById('instancing').click()" });
await press('Digit4', '4');
await sleep(2500);
expect((await text('said')) === '100000 cubes', 'instancing: 4 says "100000 cubes"');
console.log(`     ${await text('stat')}`);
await shoot('instancing-100000');
const adapter = (await send('Runtime.evaluate', { expression: 'navigator.gpu.requestAdapter().then((a) => `${a.info.vendor} ${a.info.architecture}`)', awaitPromise: true, returnByValue: true })).result.value;
console.log(`adapter: ${adapter}`);
for (const l of logs.filter((l) => /error|panic|warn/i.test(l))) console.log(`console: ${l}`);
ws.close();
browser.kill();
console.log(failures.length ? `check-pages: ${failures.length} failed` : 'check-pages: every check passed');
process.exit(failures.length ? 1 : 0);
