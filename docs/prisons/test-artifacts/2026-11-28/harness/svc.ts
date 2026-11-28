const B='http://127.0.0.1:47922'
const login=async(b:string)=> (await (await fetch(B+'/api/auth/login',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({badgeNumber:b,password:'000000'})})).json() as any).token
const api=async(t:string,m:string,p:string,b?:any)=>{const r=await fetch(B+p,{method:m,headers:{'content-type':'application/json',authorization:'Bearer '+t},body:b?JSON.stringify(b):undefined}); const j=await r.json().catch(()=>({})) as any; console.log(m,p.slice(0,45),r.status,j.message||''); return j}
const doc=await login('UP-0004'), reh=await login('UP-0006'), off=await login('UP-0007'), wel=await login('UP-0005')
const ps:any[]=await api(off,'GET','/api/prisons/prisoners'); const id=(l:string)=>ps.find(p=>p.lastName===l).id
const types:any = await (await fetch(B+'/api/prisons/health-events/types',{headers:{authorization:'Bearer '+doc}}).catch(()=>null))
await api(doc,'POST','/api/prisons/health-events',{prisonerId:id('Kiiza'),eventType:'hospital_referral',facilityName:'Testville Regional Hospital',occurredAt:Date.now()-3600000,authorizedBy:'Dr Atim Joyce',notes:'Chest pain, referred for ECG. (fictional clinical note)'})
await api(reh,'POST','/api/prisons/programme-participations',{prisonerId:id('Kiiza'),category:'vocational',programmeName:'Carpentry workshop',status:'active',startedAt:Date.now()-86400000,notes:null})
// permission boundaries, as raw API calls
await api(off,'GET','/api/prisons/health-events')            // custodial officer: no clinical list
await api(off,'GET','/api/prisons/requests')                 // custodial officer: no complaints
await api(wel,'GET','/api/prisons/requests')                 // welfare: allowed
await api(wel,'GET','/api/prisons/health-events')            // welfare: no clinical notes
const asOff:any[] = await api(off,'GET',`/api/prisons/prisoners/${id('Kiiza')}/health-events`)
console.log('custodial officer sees notes on the file?', asOff.map(e=>e.notes))
const asDoc:any[] = await api(doc,'GET',`/api/prisons/prisoners/${id('Kiiza')}/health-events`)
console.log('health staff see notes?', asDoc.map(e=>e.notes))
