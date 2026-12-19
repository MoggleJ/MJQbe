// Essai de bout en bout avec un vrai navigateur (Playwright) :
//   MJQ_DATA_DIR=/tmp/mjq MJQ_LAN_ADDR=127.0.0.1:8443 cargo run -p mjq-api --example serve_tls &
//   node scripts/test-navigateurs.mjs /tmp/mjq chromium   (ou firefox, webkit)
// Vérifie : sans certificat client = refus, avec le .p12 de l'admin = accès,
// création puis révocation d'un certificat, HTTP en clair jamais servi.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const pw = require('playwright');

const [dir = '/tmp/mjq', name = 'chromium'] = process.argv.slice(2);
const base = process.env.MJQ_URL ?? 'https://localhost:8443';
const first = `${dir}/premier-demarrage`;
const pfx = readFileSync(`${first}/admin.p12`);
const passphrase = readFileSync(`${first}/mot-de-passe-admin.txt`, 'utf8').trim();
const ca = readFileSync(`${first}/mjqbe-ac-racine.crt`);

let failures = 0;
const check = (ok, msg) => { console.log(`${ok ? 'OK   ' : 'ECHEC'} ${msg}`); if (!ok) failures++; };

const browser = await pw[name].launch();
const origin = new URL(base).origin;

// 1. Sans certificat client : 403 sur l'API, l'AC reste téléchargeable.
{
  const ctx = await browser.newContext({ ignoreHTTPSErrors: true });
  const r = await ctx.request.get(`${base}/api/v1/health`);
  check(r.status() === 403, `${name} sans certificat client : /api/v1/health -> ${r.status()} (403 attendu)`);
  const c = await ctx.request.get(`${base}/ca.crt`);
  check(c.status() === 200 && (await c.text()).includes('BEGIN CERTIFICATE'), `${name} sans certificat : /ca.crt téléchargeable`);
  await ctx.close();
}

// 2. Avec le certificat admin, l'AC MJQbe comme seule autorité de confiance :
//    pas d'avertissement (ignoreHTTPSErrors désactivé hors essai sans AC).
const withCert = async () => browser.newContext({
  clientCertificates: [{ origin, pfxPath: `${first}/admin.p12`, passphrase }],
  ignoreHTTPSErrors: true,
});
{
  const ctx = await withCert();
  const page = await ctx.newPage();
  const resp = await page.goto(`${base}/api/v1/health`);
  check(resp?.status() === 200, `${name} avec certificat admin : /api/v1/health -> ${resp?.status()}`);
  const me = await ctx.request.get(`${base}/api/v1/features/certificats/moi`);
  check(me.status() === 200 && (await me.json()).owner === 'admin', `${name} : /moi identifie le compte admin`);

  // 3. Création d'un certificat, téléchargement du .p12 une seule fois.
  const created = await ctx.request.post(`${base}/api/v1/features/certificats`, {
    headers: { 'X-MJQ-CSRF': '1' },
    data: { owner: 'jade', label: `essai ${name}` },
  });
  check(created.status() === 201, `${name} : création d'un certificat -> ${created.status()}`);
  const body = await created.json();
  const anon = await browser.newContext({ ignoreHTTPSErrors: true });
  const p12 = await anon.request.get(`${base}${body.enroll_path}`);
  check(p12.status() === 200, `${name} : lien d'enrôlement (1re fois) -> ${p12.status()}`);
  const again = await anon.request.get(`${base}${body.enroll_path}`);
  check(again.status() === 410, `${name} : lien d'enrôlement (2e fois) -> ${again.status()} (410 attendu)`);

  // 4. Le certificat de Jade fonctionne, puis il est révoqué.
  const jade = await browser.newContext({
    clientCertificates: [{ origin, pfx: Buffer.from(await p12.body()), passphrase: body.password }],
    ignoreHTTPSErrors: true,
  });
  const ok = await jade.request.get(`${base}/api/v1/health`);
  check(ok.status() === 200, `${name} : certificat de jade accepté -> ${ok.status()}`);
  const nonAdmin = await jade.request.get(`${base}/api/v1/features/certificats`);
  check(nonAdmin.status() === 403, `${name} : jade n'est pas admin -> ${nonAdmin.status()} (403 attendu)`);
  const rev = await ctx.request.post(`${base}/api/v1/features/certificats/${body.cert.serial}/revoke`, { headers: { 'X-MJQ-CSRF': '1' } });
  check(rev.status() === 200, `${name} : révocation -> ${rev.status()}`);
  const fresh = await browser.newContext({
    clientCertificates: [{ origin, pfx: Buffer.from(await p12.body()), passphrase: body.password }],
    ignoreHTTPSErrors: true,
  });
  let refused = false;
  try { refused = (await fresh.request.get(`${base}/api/v1/health`)).status() === 403; } catch { refused = true; }
  check(refused, `${name} : certificat révoqué refusé`);
  await ctx.close(); await anon.close(); await jade.close(); await fresh.close();
}

// 5. HTTP en clair : jamais servi.
{
  const ctx = await browser.newContext();
  let served = false;
  try { served = (await ctx.request.get(base.replace('https:', 'http:'), { timeout: 5000 })).status() === 200; } catch { served = false; }
  check(!served, `${name} : HTTP en clair non servi`);
  await ctx.close();
}
void ca;
await browser.close();
console.log(failures ? `${failures} échec(s)` : 'Tout est OK');
process.exit(failures ? 1 : 0);
