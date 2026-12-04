import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
const root=process.argv[2];
assert.ok(root);
const seed=JSON.parse(readFileSync("catalog/catalog-v1.json","utf8"));
const exported=JSON.parse(readFileSync(join(root,"catalog-v1.json"),"utf8"));
const versions=JSON.parse(readFileSync(join(root,"releases-v1.json"),"utf8"));
assert.deepEqual(exported,seed);
assert.equal(versions.schema_version,1);
assert.equal(versions.catalog_revision,seed.revision);
const configured=new Set(seed.entries.map(e=>e.provider).filter(Boolean));
assert.equal(versions.providers.length,configured.size);
assert.deepEqual(new Set(versions.providers.map(v=>v.provider)),configured);
for(const p of versions.providers){
 if(p.snapshot){
  assert.equal(p.snapshot.provider,p.provider);assert.equal(p.snapshot.schema_version,1);
  assert.ok(p.snapshot.releases.length>0);
 }
}
console.log("Website export contract passed:",seed.entries.length,"entries,",versions.providers.length,"providers");

assert.ok(Array.isArray(versions.observations));
const mapped = new Set(versions.observations.map(o=>o.entry));
assert.equal(mapped.size,versions.observations.length);
for(const e of seed.entries.filter(e=>!e.provider))assert.ok(mapped.has(e.id),e.id);
for(const o of versions.observations){assert.ok(seed.entries.some(e=>e.id===o.entry));assert.ok(["official_metadata","third_party_metadata","related_release","reference_only"].includes(o.confidence));assert.ok(o.source.startsWith("https://"));assert.equal("assets" in o,false);assert.equal("download_url" in o,false);}