// Minimal WebDriver client for tauri-driver. Usage: bun wd.ts <cmd> [args]
const BASE = "http://127.0.0.1:4444";
const S = process.env.WD_STATE ?? "/tmp/pleadli-016/session";
import { existsSync, readFileSync, writeFileSync } from "fs";
async function call(method: string, path: string, body?: unknown) {
  const r = await fetch(BASE + path, { method, headers: { "content-type": "application/json" }, body: body ? JSON.stringify(body) : undefined });
  const j: any = await r.json().catch(() => ({}));
  if (!r.ok) throw new Error(`${method} ${path}: ${JSON.stringify(j).slice(0, 400)}`);
  return j.value;
}
const sid = () => readFileSync(S, "utf8").trim();
const [cmd, ...a] = process.argv.slice(2);
if (cmd === "start") {
  const v = await call("POST", "/session", { capabilities: { alwaysMatch: { "tauri:options": { application: a[0] } } } });
  writeFileSync(S, v.sessionId ?? v.session_id ?? "");
  console.log("session", readFileSync(S, "utf8"));
} else if (cmd === "js") {
  const v = await call("POST", `/session/${sid()}/execute/sync`, { script: a[0], args: [] });
  console.log(typeof v === "string" ? v : JSON.stringify(v, null, 1));
} else if (cmd === "shot") {
  const v = await call("GET", `/session/${sid()}/screenshot`);
  await Bun.write(a[0], Buffer.from(v, "base64"));
  console.log("saved", a[0]);
} else if (cmd === "size") {
  await call("POST", `/session/${sid()}/window/rect`, { width: +a[0], height: +a[1] });
} else if (cmd === "stop") {
  await call("DELETE", `/session/${sid()}`);
}
const exec = (script: string) => call("POST", `/session/${sid()}/execute/sync`, { script, args: [] });
if (cmd === "click") {
  console.log(await exec(`const t=${JSON.stringify(a[0])};const n=+${JSON.stringify(a[1]??"0")};const matched=[...document.querySelectorAll('button,a,[role=button],[role=tab],[role=menuitem],[role=option],label,summary')].filter(e=>e.offsetParent&&(e.innerText||e.getAttribute('aria-label')||'').trim().toLowerCase().includes(t.toLowerCase()));const exact=matched.filter(e=>(e.innerText||e.getAttribute("aria-label")||"").trim().toLowerCase()===t.toLowerCase());const els=exact.length?exact:matched;if(!els[n])return 'NOT FOUND '+t+' ('+els.length+')';els[n].scrollIntoView({block:'center'});els[n].click();return 'clicked '+els[n].innerText.slice(0,40).replace(/\\n/g,' ');`));
} else if (cmd === "fill") {
  // fill <label-or-placeholder-substring> <value> [index]
  console.log(await exec(`const t=${JSON.stringify(a[0])}.toLowerCase(),v=${JSON.stringify(a[1])},n=+${JSON.stringify(a[2]??"0")};const ins=[...document.querySelectorAll('input,textarea')].filter(e=>e.offsetParent&&e.type!=='checkbox'&&e.type!=='radio');const key=e=>((e.labels&&e.labels[0]?e.labels[0].innerText:'')+' '+(e.placeholder||'')+' '+(e.name||'')+' '+(e.id||'')+' '+(e.getAttribute('aria-label')||'')).toLowerCase();const m=ins.filter(e=>key(e).includes(t));if(!m[n])return 'NO INPUT '+t+' have: '+ins.map(key).join(' | ');const e=m[n];const proto=e.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,v);e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}));return 'filled '+key(e).trim();`));
} else if (cmd === "text") {
  console.log(await exec(`return document.body.innerText.slice(0,${+(a[0]??2500)})`));
} else if (cmd === "inputs") {
  console.log(await exec(`return [...document.querySelectorAll('input,textarea,select,button')].filter(e=>e.offsetParent).map(e=>e.tagName+':'+(e.type||'')+':'+((e.labels&&e.labels[0]?e.labels[0].innerText:'')+'|'+(e.placeholder||'')+'|'+(e.innerText||'').slice(0,30)).replace(/\\n/g,' ')).join('\\n')`));
}

await Bun.sleep(1000);
