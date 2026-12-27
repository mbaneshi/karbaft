// The owner's sign-in, on a screen: rehearsal-screen.js CONTAINER was.json OUT.png
// The container has no network, so a local TLS door hands each connection to it through `docker exec`.
const { chromium } = require('playwright');
const tls = require('tls'), fs = require('fs'), path = require('path'), os = require('os');
const { spawn, execFileSync } = require('child_process');
const [box, wasFile, out] = process.argv.slice(2);
const host = 'shokufeh.rehearsal.test';
const run = (...a) => execFileSync('docker', ['exec', box, ...a]).toString();
const port = run('awk', '$1 == "shokufeh" { print $3 }', '/etc/karb/instances').trim();
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'screen-'));
execFileSync('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '1', '-subj', `/CN=${host}`,
  '-keyout', `${dir}/k`, '-out', `${dir}/c`], { stdio: 'ignore' });
const pipe = `import os,socket,sys,threading
s=socket.create_connection(("127.0.0.1",${port}))
def up():
    while (d:=os.read(0,65536)): s.sendall(d)
threading.Thread(target=up,daemon=True).start()
while (d:=s.recv(65536)): os.write(1,d)`;
const door = tls.createServer({ key: fs.readFileSync(`${dir}/k`), cert: fs.readFileSync(`${dir}/c`), ALPNProtocols: ['http/1.1'] }, (c) => {
  const p = spawn('docker', ['exec', '-i', box, 'python3', '-c', pipe]);
  c.pipe(p.stdin); p.stdout.pipe(c);
  c.on('error', () => p.kill()); c.on('close', () => p.kill()); p.stdin.on('error', () => {});
});
door.listen(443, '127.0.0.1', async () => {
  const { password } = JSON.parse(fs.readFileSync(wasFile));
  const browser = await chromium.launch({ args: [`--host-resolver-rules=MAP ${host} 127.0.0.1`, '--no-proxy-server'] });
  try {
    const page = await browser.newPage({ ignoreHTTPSErrors: true, viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2 });
    await page.goto(`https://${host}/admin`, { waitUntil: 'networkidle', timeout: 60000 });
    // The password tab, when the page opens on the SMS one.
    const password_box = page.locator('#password');
    await password_box.waitFor({ state: 'attached', timeout: 30000 });
    if (!(await password_box.isVisible())) await page.getByText('رمز عبور').first().click();
    await page.locator('#username').fill('owner');
    await password_box.fill(password);
    await password_box.press('Enter');
    await password_box.waitFor({ state: 'detached', timeout: 30000 });
    await page.waitForLoadState('networkidle');
    await page.screenshot({ path: out });
    console.log(`STEP 3 PASS  the owner signs in on the screen: ${out}`);
  } catch (e) {
    console.log(`STEP 3 FAIL  the owner's sign-in on the screen: ${e.message.split('\n')[0]}`);
    process.exitCode = 1;
  } finally {
    await browser.close();
    door.close();
    process.exit();
  }
});
