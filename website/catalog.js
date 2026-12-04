const status=document.querySelector("#status"),list=document.querySelector("#list"),search=document.querySelector("#search"),kind=document.querySelector("#kind");
const element=(tag,text)=>{const e=document.createElement(tag);e.textContent=text;return e};
try{
 const get=async p=>{const r=await fetch(p);if(!r.ok)throw Error("Unavailable");return r.json()};
 const [catalog,versions]=await Promise.all([get("catalog-v1.json"),get("releases-v1.json")]);
 if(catalog.schema_version!==1||versions.schema_version!==1||catalog.revision!==versions.catalog_revision)throw Error("Schema mismatch");
 const views=new Map(versions.providers.map(v=>[v.provider,v]));
 const observations=new Map((versions.observations??[]).map(o=>[o.entry,o]));
 const kinds=[...new Set(catalog.entries.map(e=>e.kind))].sort();
 for(const k of kinds){const o=element("option",k.replaceAll("_"," "));o.value=k;kind.append(o)}
 function draw(){
  const q=search.value.trim().toLowerCase();list.replaceChildren();
  const rows=catalog.entries.filter(e=>(!kind.value||e.kind===kind.value)&&(!q||(e.name+" "+e.kind).toLowerCase().includes(q)));
  status.textContent=rows.length+" technologies · revision "+catalog.revision+" · snapshot data, not installed support";
  for(const e of rows){const card=element("article","");card.append(element("h2",e.name),element("small",e.kind.replaceAll("_"," ")+" · Tier "+e.tier));
   const view=views.get(e.provider);if(view?.snapshot){const releases=view.snapshot.releases;const stable=releases.find(r=>r.channel==="stable"||r.channel==="lts");const lts=releases.find(r=>r.channel==="lts");const stale=Date.now()/1000-view.snapshot.fetched_at>=21600||view.status!=="fresh";card.append(element("p",(stale?"Stale":"Cached")+" · "+releases.length+" releases"),element("p","Latest stable: "+(stable?.version??"Unknown")),element("p","LTS: "+(lts?.version??"Not supplied")),element("small","Fetched "+new Date(view.snapshot.fetched_at*1000).toISOString()))}
   else card.append(element("p",e.provider?"Live provider snapshot not available":"Catalog only"));
   const o=observations.get(e.id);if(o){const stale=o.fetched_at&&Date.now()/1000-o.fetched_at>=86400;card.append(element("p",o.confidence.replaceAll("_"," ")+" · "+(stale?"stale":o.status)),element("p",o.scope),element("p","Reported version: "+(o.version??"Not supplied")),element("small","Source: "+o.source));if(o.fetched_at)card.append(element("small","Checked "+new Date(o.fetched_at*1000).toISOString()));}
   if(e.docs)card.append(element("p",e.docs));list.append(card);
  }
 }
 search.addEventListener("input",draw);kind.addEventListener("change",draw);draw();
}catch{status.textContent="Catalog unavailable or snapshot schema mismatch."}
