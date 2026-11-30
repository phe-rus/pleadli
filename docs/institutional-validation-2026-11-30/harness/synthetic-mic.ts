import {readFileSync} from 'node:fs';
const sid=readFileSync('/tmp/pleadli-016/session','utf8').trim();
const b64=readFileSync(process.argv[2] ?? '/tmp/pleadli-016/statement.wav').toString('base64');
const script=`navigator.mediaDevices.getUserMedia = async () => { const ctx=new AudioContext({sampleRate:16000});const raw=Uint8Array.from(atob('${b64}'),c=>c.charCodeAt(0));const audio=await ctx.decodeAudioData(raw.buffer);const src=ctx.createBufferSource();src.buffer=audio;const dst=ctx.createMediaStreamDestination();src.connect(dst);await ctx.resume();src.start();window.__acceptanceAudio={ctx,src,dst};return dst.stream;};return 'Synthetic witness audio installed for this isolated page only';`;
const r=await fetch(`http://127.0.0.1:4444/session/${sid}/execute/sync`,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({script,args:[]})});console.log((await r.json()).value);
