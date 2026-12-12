import {strict as assert} from 'node:assert';
import {test} from 'node:test';
import {module,call} from './host.mjs';
const row={date:'2026-12-12',base:'EUR',quote:'USD',rate:1.0823};
const args={symbol:'EUR/USD',range:'1mo'};
test('only declared Sovra network imports are present',()=>assert.deepEqual(WebAssembly.Module.imports(module).map(i=>`${i.module}.${i.name}`).sort(),['sovra.fetch','sovra.take_reply']));
test('WASM performs two bounded host-mediated requests and returns reference points',()=>{
 const requests=[];const value=JSON.parse(call('market_history',args,request=>{requests.push(request.url);return{status:200,body:JSON.stringify(request.url.includes('/rate/')?row:[row])};}).text);
 assert.equal(requests.length,2);assert.equal(value.status,'reference');assert.equal(value.points[0].close,1.0823);assert.equal(value.points[0].time,value.as_of);assert.equal(value.quote.price,1.0823);assert.equal(value.bars,undefined);assert.equal(value.source_date,'2026-12-12');
});
test('WASM rejects rate limiting, malformed content and oversized replies honestly',()=>{
 for(const reply of [{status:429,body:'{}'},{status:200,body:'not JSON'},{error:'secret upstream error'},{status:200,body:'x'.repeat(262144)}]){
  const output=call('market_history',args,()=>reply),value=JSON.parse(output.text);assert.equal(value.status,'unavailable');assert.equal(value.quote,undefined);assert.deepEqual(value.points,[]);assert.ok(!output.text.includes('secret upstream'));
 }
});
test('injected currency paths never contact the network',()=>assert.match(call('market_history',{symbol:'../USD',range:'1mo'},()=>{throw Error('network called');}).error,/currency pair/));
