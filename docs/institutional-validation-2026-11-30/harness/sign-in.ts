const wd='/tmp/pleadli-016/h/wd.ts';const who=process.argv[2];
async function go(...args:string[]){const p=Bun.spawn(['/home/laniina/.bun/bin/bun',wd,...args],{stdout:'pipe'});const out=await new Response(p.stdout).text();if(await p.exited)throw Error(out);console.log(out.trim());return out}
if(who)await go('click',who);await Bun.sleep(350);await go('fill','PIN','000000');await Bun.sleep(650);
