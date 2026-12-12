import {readFileSync} from 'node:fs';
import {strict as assert} from 'node:assert';
export const module=new WebAssembly.Module(readFileSync(process.env.SOVRA_TEST_WASM || 'plugin.wasm'));
export function call(name,args,respond=()=>({error:'offline'})){
 let instance,pending;
 instance=new WebAssembly.Instance(module,{sovra:{
  fetch(pointer,length){const request=JSON.parse(new TextDecoder().decode(new Uint8Array(instance.exports.memory.buffer,pointer,length)));assert.equal(request.method,'GET');assert.ok(request.url.startsWith('https://api.frankfurter.dev/v2/'));assert.deepEqual(request.headers,{Accept:'application/json'});pending=new TextEncoder().encode(JSON.stringify(respond(request)));return pending.length;},
  take_reply(pointer){new Uint8Array(instance.exports.memory.buffer,pointer,pending.length).set(pending);pending=null;}
 }});
 const {memory,sovra_alloc,sovra_call}=instance.exports;
 const put=text=>{const bytes=new TextEncoder().encode(text),pointer=sovra_alloc(bytes.length);new Uint8Array(memory.buffer,pointer,bytes.length).set(bytes);return[pointer,bytes.length];};
 const nameBuffer=put(name),argsBuffer=put(JSON.stringify(args)),value=sovra_call(...nameBuffer,...argsBuffer);
 const pointer=Number(value>>32n),length=Number(value&0xffffffffn);assert.ok(length<=262144);
 return JSON.parse(new TextDecoder().decode(new Uint8Array(memory.buffer,pointer,length)));
}
