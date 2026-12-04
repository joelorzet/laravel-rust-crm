// Captures the screenshots in docs/screenshots from a headless Chrome with a throwaway profile, so no
// extension, tab or bookmark of yours can appear in them. It only reads: nothing it fills in is submitted.
//
// Needs the app running on freshly seeded data (`cargo run -- migrate:fresh --force --seed`).
// Usage: node scripts/capture-screenshots.mjs [base-url] [out-dir]
// Set CHROME_PATH when Chrome isn't at the macOS default location.
import { spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const base = process.argv[2] ?? 'http://localhost:8471';
const outDir = process.argv[3] ?? 'docs/screenshots';
const profileDir = mkdtempSync(join(tmpdir(), 'crm-screenshots-'));
const PORT = 9337;
const CHROME = process.env.CHROME_PATH ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

mkdirSync(outDir, { recursive: true });

const chrome = spawn(CHROME, [
    '--headless=new',
    `--remote-debugging-port=${PORT}`,
    `--user-data-dir=${profileDir}`,
    '--window-size=1440,900',
    '--hide-scrollbars',
    '--no-first-run',
    '--no-default-browser-check',
    '--disable-extensions',
    'about:blank',
]);
chrome.stderr.on('data', () => {});

async function target() {
    for (let i = 0; i < 50; i++) {
        try {
            const list = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
            const page = list.find((t) => t.type === 'page');
            if (page) return page.webSocketDebuggerUrl;
        } catch {}
        await sleep(200);
    }
    throw new Error('Chrome did not start');
}

const ws = new WebSocket(await target());
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
let nextId = 0;
const pending = new Map();
ws.addEventListener('message', (event) => {
    const message = JSON.parse(event.data);
    if (message.id && pending.has(message.id)) {
        const { resolve, reject } = pending.get(message.id);
        pending.delete(message.id);
        if (message.error) {
            reject(new Error(JSON.stringify(message.error)));
        } else {
            resolve(message.result);
        }
    }
});
const send = (method, params = {}) =>
    new Promise((resolve, reject) => {
        const id = ++nextId;
        pending.set(id, { resolve, reject });
        ws.send(JSON.stringify({ id, method, params }));
    });

const evaluate = async (expression) => {
    const { result, exceptionDetails } = await send('Runtime.evaluate', {
        expression,
        returnByValue: true,
        awaitPromise: true,
    });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
};

async function waitFor(expression, label = expression, timeout = 10000) {
    const start = Date.now();
    while (Date.now() - start < timeout) {
        if (await evaluate(`Boolean(${expression})`).catch(() => false)) return;
        await sleep(100);
    }
    await shot(`debug-${label.replace(/\W+/g, '-').slice(0, 40)}`);
    throw new Error(`Timed out waiting for ${label}`);
}

async function visit(path, ready = 'document.querySelector("main, form")') {
    await send('Page.navigate', { url: base + path });
    await sleep(300);
    await waitFor(`document.readyState === "complete" && ${ready}`, `visit ${path}`);
    await sleep(600);
}

/** Center of the first element matching `selector` whose text includes `text` (when given). */
async function centerOf(selector, text) {
    const point = await evaluate(`(() => {
        const nodes = [...document.querySelectorAll(${JSON.stringify(selector)})];
        const node = nodes.find((n) => ${text ? `n.textContent.trim().includes(${JSON.stringify(text)})` : 'true'} && n.getBoundingClientRect().width > 0);
        if (!node) return null;
        node.scrollIntoView({ block: 'center' });
        const r = node.getBoundingClientRect();
        return { x: r.x + r.width / 2, y: r.y + r.height / 2 };
    })()`);
    if (!point) throw new Error(`No element ${selector} ${text ?? ''}`);
    return point;
}

async function mouse(type, { x, y }) {
    await send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: type === 'mouseMoved' ? 0 : 1 });
}

async function click(selector, text) {
    const point = await centerOf(selector, text);
    await mouse('mouseMoved', point);
    await mouse('mousePressed', point);
    await mouse('mouseReleased', point);
    await sleep(350);
}

async function hover(selector, text) {
    await mouse('mouseMoved', await centerOf(selector, text));
    await sleep(250);
}

async function typeInto(selector, text) {
    await click(selector);
    await evaluate(`document.querySelector(${JSON.stringify(selector)}).select?.()`);
    await send('Input.insertText', { text });
    await sleep(150);
}

async function key(name) {
    const code = { Escape: 27 }[name];
    await send('Input.dispatchKeyEvent', { type: 'keyDown', key: name, code: name, windowsVirtualKeyCode: code });
    await send('Input.dispatchKeyEvent', { type: 'keyUp', key: name, code: name, windowsVirtualKeyCode: code });
    await sleep(300);
}

async function shot(name) {
    await mouse('mouseMoved', { x: 1439, y: 899 }).catch(() => {});
    const { data } = await send('Page.captureScreenshot', { format: 'png' });
    writeFileSync(join(outDir, `${name}.png`), Buffer.from(data, 'base64'));
    console.log('saved', name);
}

async function shotKeepingPointer(name) {
    const { data } = await send('Page.captureScreenshot', { format: 'png' });
    writeFileSync(join(outDir, `${name}.png`), Buffer.from(data, 'base64'));
    console.log('saved', name);
}

async function logIn(email) {
    await send('Network.clearBrowserCookies');
    await visit('/login', 'document.querySelector("input[name=email]")');
    await typeInto('input[name=email]', email);
    await typeInto('input[name=password]', 'password');
    await click('button[type=submit]');
    await waitFor('location.pathname === "/orgs"', 'login redirect');
    await sleep(600);
}

try {
    await send('Page.enable');
    await send('Network.enable');
    await send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });

    await send('Network.clearBrowserCookies');
    await visit('/login', 'document.querySelector("input[name=email]")');
    await shot('01-login');

    await logIn('owner@acme.test');
    await shot('02-organizations');

    await visit('/orgs/acme-inc');
    await shot('03-dashboard');

    await visit('/orgs/acme-inc/customers?sort=name&direction=asc', 'document.querySelector("table")');
    await shot('04-customers');

    await click('button', 'New customer');
    await waitFor('document.querySelector("[role=dialog]")', 'customer dialog');
    await sleep(400);
    await shot('05-customer-dialog');
    await key('Escape');

    await visit('/orgs/acme-inc/products', 'document.querySelector("table")');
    await hover('tr', 'Growth plan');
    await click('tr:has(td) button[aria-label="Row actions"]');
    await waitFor('document.querySelector("[role=menu]")', 'row menu');
    await sleep(300);
    await shotKeepingPointer('06-products-row-actions');
    await key('Escape');

    await click('button', 'New product');
    await waitFor('document.querySelector("[role=dialog]")', 'product dialog');
    await sleep(400);
    await shot('07-product-dialog');
    await key('Escape');

    await visit('/orgs/acme-inc/orders', 'document.querySelector("table")');
    await shot('08-orders');

    await visit('/orgs/acme-inc/orders/create', 'document.querySelector("#field-customer_id")');
    await click('#field-customer_id');
    await click('[role=option]', 'Grace Hopper');
    await click('[id="field-items.0.product_id"]');
    await click('[role=option]', 'Growth plan');
    await typeInto('input[aria-label=Quantity]', '3');
    await click('button', 'Add item');
    await click('[id="field-items.1.product_id"]');
    await click('[role=option]', 'Onboarding session');
    await shot('09-order-create');

    await visit('/orgs/acme-inc/orders', 'document.querySelector("table")');
    await click('a', '#1003');
    await waitFor('location.pathname.includes("/orders/") && document.querySelector("h1")', 'order page');
    await sleep(500);
    await shot('10-order');

    await visit('/orgs/acme-inc/projects', 'document.querySelector("table")');
    await shot('11-projects');

    await visit('/orgs/acme-inc/members', 'document.querySelector("table")');
    await click('tr:last-child [role=combobox]');
    await click('[role=option]', 'Member');
    await waitFor('document.querySelector("[role=alertdialog]")', 'role confirm');
    await sleep(400);
    await shot('12-members-role-confirm');
    await click('[role=alertdialog] button', 'Cancel');

    await logIn('viewer@acme.test');
    await visit('/orgs/acme-inc/products', 'document.querySelector("table")');
    await shot('13-viewer-products');

    await visit('/orgs/acme-inc/orders/create', 'document.querySelector("h1")');
    await shot('14-forbidden');
} catch (error) {
    console.error('FAILED:', error.message);
    process.exitCode = 1;
} finally {
    ws.close();
    const exited = new Promise((resolve) => chrome.once('exit', resolve));
    chrome.kill();
    await exited;
    rmSync(profileDir, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
