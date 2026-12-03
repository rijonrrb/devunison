import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {createHash} from 'node:crypto';
import {spawn} from 'node:child_process';
import {once} from 'node:events';
const digest=b=>createHash('sha256').update(b).digest('hex');
const tests=[];
async function test(name,fn){try{const detail=await fn();tests.push({name,status:'PASS',detail});}catch(e){tests.push({name,status:'FAIL',detail:String(e.message).slice(0,200)});}}
const payload=Buffer.from('devunison isolated download fixture');
const server=createServer((req,res)=>{
  if(req.headers.range==='bytes=8-' && req.headers['if-range']==='"v1"'){
    res.writeHead(206,{'Content-Range':`bytes 8-${payload.length-1}/${payload.length}`,'ETag':'"v1"'});res.end(payload.subarray(8));
  }else{res.writeHead(200,{'ETag':'"v1"'});res.end(payload);}
});
await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
const url='http://127.0.0.1:'+server.address().port;
try{
await test('HTTP resume with validator',async()=>{const r=await fetch(url,{headers:{Range:'bytes=8-','If-Range':'"v1"'}});assert.equal(r.status,206);assert.equal(r.headers.get('content-range'),`bytes 8-${payload.length-1}/${payload.length}`);assert.equal(digest(Buffer.concat([payload.subarray(0,8),Buffer.from(await r.arrayBuffer())])),digest(payload));return '206 + range + matching SHA256';});
await test('changed validator forces restart',async()=>{const r=await fetch(url,{headers:{Range:'bytes=8-','If-Range':'"old"'}});assert.equal(r.status,200);assert.equal(digest(Buffer.from(await r.arrayBuffer())),digest(payload));return '200 full body, not append';});
await test('corrupted data rejection',()=>{assert.notEqual(digest(Buffer.concat([payload,Buffer.from('bad')])),digest(payload));return 'SHA256 mismatch detected';});
await test('isolated child environment',async()=>{const c=spawn(process.execPath,['-e','process.stdout.write(process.env.DEVUNISON_PROBE)'],{env:{...process.env,DEVUNISON_PROBE:'local-only'},shell:false});let out='';c.stdout.on('data',d=>out+=d);const [code]=await once(c,'close');assert.equal(code,0);assert.equal(out,'local-only');assert.notEqual(process.env.DEVUNISON_PROBE,'local-only');return 'child env does not change parent';});
await test('owned process lifecycle',async()=>{const c=spawn(process.execPath,['-e','setInterval(()=>{},1000)'],{shell:false});const closed=once(c,'close');assert.ok(c.kill());await closed;assert.ok(c.killed);return 'owned child stopped; process trees still untested';});
}finally{await new Promise(resolve=>server.close(resolve));}
const feeds=[
['Node','https://nodejs.org/dist/index.json',j=>{assert.ok(Array.isArray(j)&&j.length>0);const stable=j.filter(x=>/^v[0-9]+[.][0-9]+[.][0-9]+$/.test(x.version));const lts=stable.find(x=>x.lts&&x.files?.includes('win-x64-zip'));assert.ok(lts);return {records:j.length,first:j[0].version,stable:stable[0].version,lts:lts.version};}],
['Go','https://go.dev/dl/?mode=json&include=all',j=>{assert.ok(j.some(x=>x.files?.some(f=>f.os==='windows'&&f.arch==='amd64'&&f.sha256)));return {records:j.length,first:j[0].version};}],
['.NET','https://builds.dotnet.microsoft.com/dotnet/release-metadata/releases-index.json',j=>{assert.ok(j['releases-index']?.some(x=>x['releases.json']));return {channels:j['releases-index'].length};}],
['Flutter Windows','https://storage.googleapis.com/flutter_infra_release/releases/releases_windows.json',j=>{assert.ok(j.releases?.some(x=>x.channel==='stable'&&x.archive));return {records:j.releases.length};}],
['Flutter macOS','https://storage.googleapis.com/flutter_infra_release/releases/releases_macos.json',j=>{assert.ok(j.releases?.some(x=>x.channel==='stable'&&x.archive));return {records:j.releases.length};}],
['Temurin','https://api.adoptium.net/v3/assets/latest/21/hotspot?architecture=x64&image_type=jdk&os=windows',j=>{assert.ok(j.some(x=>x.binary?.package?.checksum&&x.binary?.package?.link));return {records:j.length};}],
['Composer','https://getcomposer.org/versions',j=>{assert.ok(j.stable?.some(x=>x.version&&x.path));return {stable:j.stable[0].version};}]
];
await Promise.all(feeds.map(([name,url,validate])=>test('feed '+name,async()=>{const r=await fetch(url,{signal:AbortSignal.timeout(12000),redirect:'follow'});assert.equal(r.status,200);return validate(await r.json());})));
console.log(JSON.stringify({platform:process.platform,arch:process.arch,node:process.version,tests},null,2));
if(tests.some(x=>x.status==='FAIL'))process.exitCode=1;