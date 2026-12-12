// Explicit smoke only. Network results are never required by deterministic CI.
import {strict as assert} from 'node:assert';
import {execFileSync} from 'node:child_process';
import {call} from './host.mjs';
if(process.env.SOVRA_LIVE_SMOKE !== '1') throw Error('Set SOVRA_LIVE_SMOKE=1 for the deliberate two-request public API smoke.');
const value=JSON.parse(call('market_history',{symbol:'EUR/USD',range:'1mo'},request=>{
 const output=execFileSync('curl',['--silent','--show-error','--max-time','20','--proto','=https','--write-out','\n%{http_code}',request.url],{encoding:'utf8',maxBuffer:262144});
 const split=output.lastIndexOf('\n');return{status:Number(output.slice(split+1)),body:output.slice(0,split)};
}).text);
assert.equal(value.status,'reference',value.message);assert.ok(value.points.length>0);assert.ok(value.quote.price>0);
console.log(JSON.stringify({provider:value.provider,status:value.status,symbol:value.symbol,source_date:value.source_date,points:value.points.length}));
