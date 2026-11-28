// Seeds the ISOLATED test facility (fictional) through its own loopback API. The scenarios themselves are run in the window.
const BASE = 'http://127.0.0.1:47922'
const call = async (method: string, path: string, body?: unknown, token?: string) => {
  const r = await fetch(BASE + path, { method, headers: { 'content-type': 'application/json', ...(token ? { authorization: `Bearer ${token}` } : {}) }, body: body === undefined ? undefined : JSON.stringify(body) })
  const text = await r.text()
  let j: any = {}
  try { j = JSON.parse(text) } catch { /* not json */ }
  if (!r.ok) throw new Error(`${method} ${path} -> ${r.status} ${text.slice(0, 200)}`)
  return j
}
for (let i = 0; i < 40; i++) {
  try { await call('GET', '/api/system/state'); break } catch { await new Promise((r) => setTimeout(r, 1500)) }
}
const state = await call('GET', '/api/system/state')
console.log('state', JSON.stringify(state).slice(0, 200))
if (state.role == null || state.bootstrap) {
  await call('POST', '/api/system/onboarding/role', { role: 'facility' }).catch((e) => console.log('role:', e.message))
  const setup = await call('POST', '/api/system/onboarding/facility', {
    profile: { name: 'Test Remand and Convict Prison (fictional)', facilityNumber: 'UG-TEST-001', location: 'Testville', region: 'Central', approvedCapacity: 120, country: 'Uganda', jurisdiction: 'ug', language: 'en', badgePrefix: 'UP-', documentPrefix: 'TST' },
    numbering: { pattern: '{SEQ:4}/{YEAR}', reset: 'yearly' },
    authMode: 'pin',
    admin: { badgeNumber: 'UP-0001', name: 'Okello Moses (OIC)', password: '000000' },
  })
  console.log('setup ok')
  const t = setup.token as string
  const accounts: [string, string, string][] = [
    ['UP-0002', 'Nakato Grace (Records)', 'records'],
    ['UP-0003', 'Mugisha Peter (Gate)', 'gate'],
    ['UP-0004', 'Dr Atim Joyce (Health)', 'health'],
    ['UP-0005', 'Namutebi Sarah (Welfare)', 'welfare'],
    ['UP-0006', 'Kato David (Rehabilitation)', 'rehabilitation'],
    ['UP-0007', 'Opio Samuel (Custodial)', 'officer'],
    ['UP-0008', 'Byaruhanga Eric (IT admin)', 'facility_admin'],
  ]
  for (const [badgeNumber, name, role] of accounts) {
    await call('POST', '/api/auth/accounts', { badgeNumber, name, password: '000000', role }, t)
    console.log('account', badgeNumber, role)
  }
  const units = [
    { name: 'Remand ward A', kind: 'ward', holds: 'unconvicted', capacity: 40 },
    { name: 'Convicted ward B', kind: 'ward', holds: 'convicted', capacity: 40 },
    { name: 'Women ward', kind: 'ward', holds: 'female', capacity: 12 },
    { name: 'Sick bay', kind: 'hospital', holds: 'hospital', capacity: 6 },
  ]
  for (const u of units) await call('POST', '/api/prisons/accommodation', u, t)
  console.log('units ok')
}
