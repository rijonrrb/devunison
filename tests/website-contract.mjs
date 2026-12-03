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
assert.equal(versions.providers.length,9);
assert.equal(new Set(versions.providers.map(v=>v.provider)).size,9);
for(const p of versions.providers){
 if(p.snapshot){
  assert.equal(p.snapshot.provider,p.provider);assert.equal(p.snapshot.schema_version,1);
  assert.ok(p.snapshot.releases.length>0);
 }
}
console.log("Website export contract passed:",seed.entries.length,"entries,",versions.providers.length,"providers");
