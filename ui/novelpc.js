'use strict';
const $=s=>document.querySelector(s),T=window.__TAURI__,call=(c,a)=>T.core.invoke(c,a),esc=s=>String(s??'').replace(/[&<>"']/g,c=>'&#'+c.charCodeAt(0)+';'),n1=x=>Number(x).toLocaleString('pt-BR',{maximumFractionDigits:1});
const M=$('#m'),A=$('#t'),PAD={cor:'escuro',letra:'livro',tam:20,linha:1.7,larg:720};
let E={caps:[]},idx=0,L=null,sec=0,cfg={...PAD},ger=0,volta=[],lido=new Set;
const nomeA=c=>(c.vol!=null?`Volume ${n1(c.vol)}`:'')+(c.num!=null?`${c.vol!=null?', c':'C'}apítulo ${n1(c.num)}${c.ate?` a ${n1(c.ate)}`:''}`:c.vol==null?c.nome:'')+(c.visto?' ✓':'');
/* quanto do livro ja passou, pelo tamanho de cada parte */
const total=()=>L.tams.reduce((a,x)=>a+x,0)||1,frac=()=>{const h=M.scrollHeight-M.clientHeight;return h>4?Math.min(1,M.scrollTop/h):1};
const pct=()=>(L.tams.slice(0,sec).reduce((a,x)=>a+x,0)+L.tams[sec]*frac())/total();
/* de qual item do indice a pessoa esta */
function doIndice(){
  let r=-1;L.indice.forEach((e,i)=>{if(e.s<sec)r=i;else if(e.s===sec){const a=e.a&&acha(e.a);if(!a||a.offsetTop<=M.scrollTop+M.clientHeight*.4+M.offsetTop)r=i}});return r;
}
const acha=a=>A.querySelector(`[data-id="${CSS.escape(a)}"]`);
let sT,ult=-9;
function conta(){
  if(!L)return;const p=pct(),i=doIndice();$('#cap').textContent=i>=0?L.indice[i].t:L.titulo;$('#pct').textContent=`${Math.round(p*100)}%`;$('footer u').style.width=p*100+'%';
  $('#prox').disabled=sec>=L.tams.length-1&&idx>=E.caps.length-1;$('#ant').disabled=!sec&&!idx;
  if(i!==ult){ult=i;const l=$('#lista');l.querySelector('[aria-current]')?.removeAttribute('aria-current');l.querySelector(`[data-i="${i}"]`)?.setAttribute('aria-current','true')}
  clearTimeout(sT);sT=setTimeout(guarda,400);
}
function guarda(feita=null){clearTimeout(sT);if(L)return call('liv_pos',{idx,pos:sec+Math.min(.999,frac()),feita}).catch(()=>{})}
/* chegou ao fim desta parte: conta uma vez */
function acabou(){if(L&&!volta.length&&!lido.has(sec)){lido.add(sec);guarda(sec)}}
async function parte(i,onde=0,ancora=''){
  const g=++ger;let r;try{r=await call('liv_sec',{i})}catch(e){if(g===ger)erro(e);return}
  if(g!==ger)return;sec=i;chegou=Date.now();A.replaceChildren(r.html?limpaHtml(r.t,h=>/^(data:image\/(png|jpe?g|gif|webp);)/i.test(h)?h:/^[a-z][a-z0-9+.-]*:|^\/\//i.test(h)||!h?null:T.core.convertFileSrc(`${E.vez}/${i}/`,'livro').replaceAll('%2F','/')+encodeURIComponent(h)):limpaTxt(r.t));
  /* so imagem (capa, ilustracao): ocupa a tela */
  A.classList.toggle('so',!A.textContent.trim()&&!!A.querySelector('img'));
  if(!r.html){const t=L.indice.find(x=>x.s===i);if(t){const h=document.createElement('h2');h.textContent=t.t;A.prepend(h)}}
  const ims=[...A.querySelectorAll('img')];ims.forEach(x=>{x.loading='eager';x.onerror=()=>x.remove()});
  if(onde||ancora)await Promise.race([Promise.all(ims.map(x=>x.complete||new Promise(f=>{x.addEventListener('load',f);x.addEventListener('error',f)}))),new Promise(f=>setTimeout(f,2500))]);
  if(g!==ger)return;const a=ancora&&acha(ancora);M.scrollTop=a?a.offsetTop-M.offsetTop-20:onde*(M.scrollHeight-M.clientHeight);M.focus({preventScroll:true});ult=-9;conta();
}
const erro=e=>{L=null;A.className='';A.innerHTML=`<p class="erro">${esc(e)}</p>`;$('#cap').textContent=$('#pct').textContent=''};
async function abre(i,fim=false){
  if(i<0||i>=E.caps.length)return;const g=++ger;guarda();L=null;A.innerHTML='<p class="mu">Abrindo…</p>';fecha();
  let r;try{r=await call('liv_abre',{idx:i})}catch(e){if(g===ger){idx=i;topo();erro(e)}return}
  if(g!==ger)return;idx=i;L=r;lido=new Set;volta=[];topo();
  const n=r.tams.length,p=fim?n-.001:Math.min(r.pos||0,n-.001);await parte(Math.floor(p),p-Math.floor(p)>.998?1:p-Math.floor(p));
}
function topo(){
  const s=$('#arq');s.hidden=E.caps.length<2;s.innerHTML=E.caps.map((c,i)=>`<option value="${i}" ${i===idx?'selected':''}>${esc(nomeA(c))}</option>`).join('');$('#tit').textContent=E.titulo||L?.titulo||'';$('#vol').hidden=!volta.length;
  $('#ind').disabled=!L?.indice.length;$('#lista').innerHTML=L?`<p><b>${esc(L.titulo)}</b>${L.autor?`<br>${esc(L.autor)}`:''}</p>`+L.indice.map((e,i)=>`<button data-i="${i}" style="padding-left:${14+Math.min(e.n,4)*16}px">${esc(e.t)}</button>`).join(''):'';
}
const prox=()=>{if(!L)return idx<E.caps.length-1&&abre(idx+1);acabou();if(sec<L.tams.length-1)parte(sec+1);else if(idx<E.caps.length-1)abre(idx+1)};
const ant=()=>{if(!L)return;if(M.scrollTop>80)M.scrollTop=0;else if(sec)parte(sec-1);else if(idx)abre(idx-1,true)};
M.addEventListener('scroll',()=>{if(!L)return;conta();if(M.scrollTop+M.clientHeight>=M.scrollHeight-40&&M.scrollHeight>M.clientHeight+60)acabou()});
/* parte que cabe na tela: depois de um tempo olhando, conta como lida */
let chegou=0;setInterval(()=>{if(L&&Date.now()-chegou>5000&&document.hasFocus()&&M.scrollHeight<=M.clientHeight+60)acabou()},1000);
$('#prox').onclick=prox;$('#ant').onclick=ant;$('#arq').onchange=e=>abre(+e.target.value);
const pula=(s,a)=>{if(s!==sec||a){volta.push([sec,frac()]);$('#vol').hidden=false}parte(s,0,a)};
$('#vol').onclick=()=>{const v=volta.pop();$('#vol').hidden=!volta.length;if(v)parte(v[0],v[1])};
A.onclick=async e=>{const a=e.target.closest('a[data-h]');if(!a)return;e.preventDefault();const d=await call('liv_link',{i:sec,h:a.dataset.h});if(d)pula(d.s,d.a)};
/* janelinhas do topo */
const jan=[['#ind','#lista'],['#apa','#ap']],fecha=()=>jan.forEach(([b,j])=>{$(j).hidden=true;$(b).setAttribute('aria-expanded',false)});
for(const[b,j]of jan)$(b).onclick=()=>{const v=$(j).hidden;fecha();if(v){$(j).hidden=false;$(b).setAttribute('aria-expanded',true);const c=$(j).querySelector('[aria-current]');if(c)$(j).scrollTop=c.offsetTop-120}};
$('#lista').onclick=e=>{const b=e.target.closest('[data-i]');if(!b)return;const x=L.indice[b.dataset.i];fecha();parte(x.s,0,x.a)};
M.addEventListener('mousedown',fecha);
function veste(){
  const r=document.documentElement;r.dataset.cor=cfg.cor;r.dataset.letra=cfg.letra;r.style.setProperty('--tam',cfg.tam+'px');r.style.setProperty('--linha',cfg.linha);r.style.setProperty('--larg',cfg.larg+'px');
  document.querySelectorAll('#ap .ch').forEach(c=>c.querySelectorAll('button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.v===cfg[c.dataset.k])));
  document.querySelectorAll('#ap input').forEach(i=>{i.value=cfg[i.dataset.k];i.nextElementSibling.textContent=i.dataset.k==='linha'?n1(cfg.linha):cfg[i.dataset.k]});
}
function muda(k,v){const f=L?frac():0;cfg[k]=v;veste();if(L)M.scrollTop=f*(M.scrollHeight-M.clientHeight);clearTimeout(muda.t);muda.t=setTimeout(()=>call('set_setting',{k:'leitornovel',v:JSON.stringify(cfg)}),300)}
$('#ap').onsubmit=e=>e.preventDefault();$('#ap').onclick=e=>{const b=e.target.closest('[data-v]');if(b)muda(b.parentNode.dataset.k,b.dataset.v)};$('#ap').oninput=e=>muda(e.target.dataset.k,+e.target.value);
const cheia=()=>{if(document.fullscreenElement)document.exitFullscreen();else document.documentElement.requestFullscreen().catch(()=>{})};$('#cheia').onclick=cheia;document.addEventListener('fullscreenchange',()=>document.body.classList.toggle('cheia',!!document.fullscreenElement));
const desce=d=>{if(d>0&&M.scrollTop+M.clientHeight>=M.scrollHeight-6)return prox();M.scrollBy({top:d*(M.clientHeight-70),behavior:'smooth'})};
document.addEventListener('keydown',e=>{if(e.altKey||e.target.matches('select,input')||e.target.matches('button')&&(e.key===' '||e.key==='Enter'))return;const t=d=>muda('tam',Math.max(14,Math.min(34,cfg.tam+d)));
  const K={ArrowRight:prox,ArrowLeft:ant,' ':()=>desce(e.shiftKey?-1:1),PageDown:()=>desce(1),PageUp:()=>desce(-1),f:cheia,'+':()=>t(1),'=':()=>t(1),'-':()=>t(-1),Escape:()=>$('#lista').hidden&&$('#ap').hidden?0:fecha()}[e.key];if(K&&!(e.ctrlKey&&!/[+=-]/.test(e.key))){e.preventDefault();K()}});
addEventListener('beforeunload',()=>guarda());
async function comeca(){E=await call('liv_estado');try{cfg={...PAD,...JSON.parse((await call('settings')).leitornovel||'{}')}}catch{}veste();abre(E.idx||0)}
T.event.listen('abrir',comeca);comeca();
T.event.listen('tauri://drag-drop',e=>{const p=(e.payload?.paths||[]).find(x=>/\.(epub|txt|cb[zr])$/i.test(x));if(p)call('abre_quadrinho',{path:p}).catch(erro)});
