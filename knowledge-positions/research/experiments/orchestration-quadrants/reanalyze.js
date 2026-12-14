// Run from the experiment folder: node reanalyze.js > reproduced-totals.json
const data=require('./results.json');
const reanalyze=function reanalyze(data){
 const avg=a=>a.reduce((s,x)=>s+x,0)/a.length;
 const median=a=>{const t=[...a].sort((a,b)=>a-b),n=t.length;return (t[Math.floor((n-1)/2)]+t[Math.floor(n/2)])/2};
 const describe=p=>({n:p.length,improved:p.filter(x=>x.y>0).length,worse:p.filter(x=>x.y<0).length,unchanged:p.filter(x=>x.y===0).length,meanDelta:avg(p.map(x=>x.y)),medianDelta:median(p.map(x=>x.y)),meanRatio:p[0].ratio===undefined?null:avg(p.map(x=>x.ratio))});
 let seed=20261211;const rng=()=>{seed=(seed+0x6D2B79F5)>>>0;let x=Math.imul(seed^(seed>>>15),seed|1);x^=x+Math.imul(x^(x>>>7),x|61);return ((x^(x>>>14))>>>0)/4294967296};
 const boot=(rows)=>{const draws=[];for(let i=0;i<20000;i++){const w=rows.map(()=>-Math.log(Math.max(rng(),1e-12)));draws.push(rows.reduce((s,r,j)=>s+r*w[j],0)/w.reduce((s,x)=>s+x,0));}draws.sort((a,b)=>a-b);return {q025:draws[500],median:draws[10000],q975:draws[19499],fractionPositive:draws.filter(x=>x>0).length/draws.length}};
 const out={};for(const key of ["baseline","architectureChanges"]){const p=data[key].points;const tasks=[...new Set(p.map(x=>x.label.split(" / ")[0]))];const taskRows=tasks.map(t=>({task:t,...describe(p.filter(x=>x.label.startsWith(t+" / ")))}));const values=taskRows.map(x=>x.meanDelta);const loo=values.map((_,i)=>avg(values.filter((_,j)=>i!==j)));const groups=[...new Set(p.map(x=>x.group))].map(g=>{const sub=p.filter(x=>x.group===g);return {group:g,...describe(sub),bayesianTaskReweighting:boot(sub.map(x=>x.y))}});out[key]={...describe(p),taskRows,groups,bayesianTaskReweighting:boot(values),leaveOneTaskOut:{min:Math.min(...loo),max:Math.max(...loo)},higherTokens:p.filter(x=>x.ratio>1).length,lowerTokens:p.filter(x=>x.ratio<1).length,equalTokens:p.filter(x=>x.ratio===1).length};}
 const ret=data.retrievalChanges.points;out.retrievalChanges={...describe(ret),meanRankingDelta:avg(ret.map(x=>x.x)),rankImproves:ret.filter(x=>x.x>0).length,rankWorsens:ret.filter(x=>x.x<0).length,groups:[..."ABCD"].map(g=>{const p=ret.filter(x=>x.group===g);return {group:g,...describe(p),meanRankingDelta:avg(p.map(x=>x.x)),rankImproves:p.filter(x=>x.x>0).length,rankWorsens:p.filter(x=>x.x<0).length}})};return out;
};
console.log(JSON.stringify(reanalyze(data),null,2));
