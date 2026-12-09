// External audit model only; no application dependency. Run with existing Node.
const names=["Cargo.toml","Cargo.lock","toolchain.txt","lock-inventory.json","monitor.json"];
const marker="R02A COLLECTION ONLY — independent readback required";
const cap=4194304;
const refs={"eframe@0.38.0":"3b97e2e4b2c3b6322927d71869d13046eccaf0e7c8dd6f41da503a4d5aca5278","egui@0.38.0":"e31ec8afef9124ff0d878187fc02023e61af8823e328bbefd4a4c2b112ca438b","wgpu@30.0.0":"6d8f4bd44d92da5270f03409dba9f952dab24f128e05d6a554926101d1bf9114"};
const registry="registry+https://github.com/rust-lang/crates.io-index";
function need(ok){if(!ok)throw Error("rejected")}
function parse(t){
 const b=t.split(/^\[\[package\]\][ \t]*\r?$/m);need(b.length>1&&/^version = 4\r?$/m.test(b[0]));
 const seen=new Set(), out={};let roots=0;
 for(const p of b.slice(1)){
  const f={};let deps=false,sd=false;
  for(const l of p.split(/\r?\n/)){
   if(/^\s*$/.test(l))continue;
   if(deps){if(l==="]"){deps=false;continue}need(/^ "[A-Za-z0-9_.+ ():/#-]+",$/.test(l));continue}
   if(l==="dependencies = ["){need(!sd);sd=deps=true;continue}
   const a=l.match(/^(name|version|source|checksum) = "([^"]+)"$/);need(a&&!Object.hasOwn(f,a[1]));f[a[1]]=a[2];
  }
  need(!deps&&/^[A-Za-z0-9_-]+$/.test(f.name||"")&&/^\d+\.\d+\.\d+([+-][A-Za-z0-9.+-]+)?$/.test(f.version||""));
  const k=f.name+"@"+f.version;need(!seen.has(k.toLowerCase()));seen.add(k.toLowerCase());
  if(!Object.hasOwn(f,"source")){need(k==="r02-resolution@0.0.0"&&!Object.hasOwn(f,"checksum"));roots++;continue}
  need(f.source===registry&&/^[a-f0-9]{64}$/.test(f.checksum||""));out[k]=f.checksum;
 }
 need(roots===1);for(const k in refs)need(out[k]===refs[k]);
 for(const n of ["eframe","egui","egui-wgpu","wgpu"]){const k=Object.keys(out).filter(k=>k.startsWith(n+"@"));need(k.length===1&&k[0]===n+"@"+(n==="wgpu"?"30.0.0":"0.38.0"))}
 return out;
}
function monitor(base,prev,now,disk,time){
 need(base.length>0&&base.length===now.length&&prev.length===now.length);
 let sum=0;
 for(const [name,b] of base){const a=now.filter(x=>x[0]===name),p=prev.filter(x=>x[0]===name);need(a.length===1&&p.length===1&&[b,a[0][1],p[0][1]].every(x=>Number.isSafeInteger(x)&&x>=0)&&a[0][1]>=b&&a[0][1]>=p[0][1]);sum+=a[0][1]-b}
 need(sum<1073741824&&disk>=0&&disk<4294967296&&time>=0&&time<480);
}
function evidence(lines,decode,hash){
 let index=0,total=0,active=null,done=false;const out={};
 function finish(){if(!active)return;const raw=decode(active.parts.join(""));need(raw.length===active.n&&hash(raw).toLowerCase()===active.h.toLowerCase());out[active.name]=raw;active=null}
 for(const l of lines){
  need(!done);
  if(l===marker){finish();need(index===names.length);done=true;continue}
  let m=l.match(/^EVIDENCE (\S+) SHA256=([a-fA-F0-9]{64}) BYTES=(\d+)$/);
  if(m){finish();const n=Number(m[3]);need(m[1]===names[index++]&&Number.isSafeInteger(n)&&n>0&&total+n<=cap&&(m[1]!=="Cargo.lock"||n<=1048576));total+=n;active={name:m[1],h:m[2],n,parts:[],offset:0};continue}
  m=l.match(/^DATA (\S+) (\d+) ([A-Za-z0-9+/=]+)$/);
  need(m&&active&&m[1]===active.name&&Number(m[2])===active.offset&&m[3].length<=3000);
  active.offset+=m[3].length;need(active.offset<=4*Math.ceil(active.n/3));active.parts.push(m[3]);
 }
 need(done);return out;
}
function run(decode,hash,encode,print){
 let count=0;function test(n,w,f){let ok=true;try{f()}catch{ok=false}if(ok!==w)throw Error(n);count++;print("PASS "+n)}
 const block=(k,h)=>{const [n,v]=k.split("@");return '[[package]]\nname = "'+n+'"\nversion = "'+v+'"\nsource = "'+registry+'"\nchecksum = "'+h+'"\n'};
 const lock='version = 4\n[[package]]\nname = "r02-resolution"\nversion = "0.0.0"\n'+Object.entries({...refs,"egui-wgpu@0.38.0":"a".repeat(64)}).map(([k,h])=>block(k,h)).join("");
 for(const [n,t,w] of [["valid",lock,true],["CRLF",lock.replace(/\n/g,"\r\n"),true],["version",lock.replace("version = 4","version = 3"),false],["source",lock.replace(registry,"git+invalid"),false],["hash",lock.replace(refs["eframe@0.38.0"],"b".repeat(64)),false],["duplicate",lock+block("egui@0.38.0",refs["egui@0.38.0"]),false],["missing name",lock.replace('name = "egui"\n',""),false],["drift",lock+block("wgpu@29.0.0","c".repeat(64)),false],["unclosed",lock+"dependencies = [\n",false],["duplicate deps",lock+"dependencies = [\n]\ndependencies = [\n]\n",false]])test("lock "+n,w,()=>parse(t));
 const b=[["a",10]],p=[["a",20]];
 for(const [n,a,d,t,w] of [["below",[["a",30]],4294967295,479,true],["network",[["a",1073741834]],0,0,false],["disk",[["a",30]],4294967296,0,false],["time",[["a",30]],0,480,false],["reset",[["a",19]],0,0,false],["missing",[],0,0,false],["null",[["a",null]],0,0,false]])test("monitor "+n,w,()=>monitor(b,p,a,d,t));
 const raw=Array.from({length:5120},(_,i)=>i%256),s=encode(raw),h=hash(raw);
 const lines=names.flatMap(n=>["EVIDENCE "+n+" SHA256="+h+" BYTES="+raw.length,...Array.from({length:Math.ceil(s.length/3000)},(_,i)=>"DATA "+n+" "+i*3000+" "+s.slice(i*3000,(i+1)*3000))]).concat(marker);
 for(const [n,l,w] of [["complete",lines,true],["no marker",lines.slice(0,-1),false],["missing file",lines.slice(4),false],["truncated",lines.filter((_,i)=>i!==3),false],["duplicate",[lines[0],...lines],false],["after marker",[...lines,marker],false],["wrong hash",[lines[0].replace(h,"0".repeat(64)),...lines.slice(1)],false],["cap",[lines[0].replace("5120","4194305"),...lines.slice(1)],false],["lock cap",lines.map(l=>l.startsWith("EVIDENCE Cargo.lock")?l.replace("5120","1048577"):l),false],["offset",lines.map((l,i)=>i===1?l.replace(" 0 "," 1 "):l),false]])test("evidence "+n,w,()=>evidence(l,decode,hash));
 print("TOTAL "+count);
}
if(typeof require==="function"&&typeof module!=="undefined"&&require.main===module){
 const crypto=require("node:crypto");
 run(s=>{const b=Buffer.from(s,"base64");need(b.toString("base64")===s);return b},b=>crypto.createHash("sha256").update(Buffer.from(b)).digest("hex"),b=>Buffer.from(b).toString("base64"),console.log);
}
