const B='http://127.0.0.1:47922'
const login=async(b:string)=> (await (await fetch(B+'/api/auth/login',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({badgeNumber:b,password:'000000'})})).json() as any).token
const api=async(t:string,m:string,p:string,b?:any)=>{const r=await fetch(B+p,{method:m,headers:{'content-type':'application/json',authorization:'Bearer '+t},body:b?JSON.stringify(b):undefined}); const j=await r.json().catch(()=>({})) as any; if(!r.ok) console.log('ERR',m,p,r.status,j.message); return j}
const off=await login('UP-0007'), rec=await login('UP-0002')
const ps:any[]=await api(off,'GET','/api/prisons/prisoners'); const us:any[]=await api(off,'GET','/api/prisons/accommodation')
const P=(l:string)=>ps.find(p=>p.lastName===l).id, U=(n:string)=>us.find(u=>u.name===n).id
for (const [l,u] of [['Kiiza','Convicted ward B'],['Ssemwogerere','Remand ward A'],['Lutalo','Remand ward A'],['Nabirye','Women ward']]) await api(off,'POST','/api/prisons/accommodation/place',{prisonerId:P(l),unitId:U(u)})
await api(rec,'POST','/api/prisons/court-productions',{prisonerId:P('Ssemwogerere'),courtReference:'Chief Magistrate Testville, Court 2',productionDate:Date.now()+86400000,purpose:'Mention',productionMethod:'physical'})
const o=await api(rec,'POST','/api/prisons/discharge-orders',{prisonerId:P('Lutalo'),releaseType:'bail',releasedAt:Date.now(),orderedBy:'Magistrate Court Testville',basis:'Bail order dated today, ref BO/17/2026',notes:null,exception:null})
console.log('discharge order', o.state, o.id)
