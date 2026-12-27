const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();
for(const [port,id] of [[5403,'x-steps'],[5405,'x-today'],[5405,'x-roadmap']])for(const w of [360,1280]){const p=await(await b.newContext({viewport:{width:w,height:700},reducedMotion:'no-preference'})).newPage();await p.goto(`http://127.0.0.1:${port}/`);
const sel=(await p.locator('main section').evaluateAll(s=>s.map(x=>[...x.querySelectorAll('.l-grid')].map(g=>g.id)[0])));const k=id=='x-roadmap'?2:0;const g=sel[k];
const st=()=>p.evaluate(g=>{const e=document.getElementById(g);return [...e.children].map(c=>(+getComputedStyle(c).opacity).toFixed(2)).join(' ')},g);
const early=await st();
const samples=[];if(k){for(const f of [.95,.8,.6,.4]){await p.evaluate(([g,f])=>{const r=document.getElementById(g).getBoundingClientRect();scrollBy({top:r.top-innerHeight*f,behavior:'instant'})},[g,f]);await p.waitForTimeout(80);samples.push(await st())}}else{for(const t of [150,300,600]){await p.waitForTimeout(t);samples.push(await st())}}
await p.evaluate(g=>document.getElementById(g).scrollIntoView({block:'center',behavior:'instant'}),g);await p.waitForTimeout(1500);console.log(port,id,w,'|',early,'|',samples.join(' | '),'| end',await st());await p.screenshot({path:`${__dirname}/mo-${port}-${id}-${w}.png`})}
await b.close()})()
