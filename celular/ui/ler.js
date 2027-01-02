/* ---------- ler no celular o que esta no PC: paginas de manga e texto de novel ---------- */
const LP={rola:{},tam:19,linha:1.65,cor:'escuro',letra:'livro'};let lc={...LP};try{lc={...LP,...JSON.parse(localStorage.ler||'{}')}}catch{}
const lcG=()=>{try{localStorage.ler=JSON.stringify(lc)}catch{}};
const capsDe=i=>le(i)&&D['caps/'+i.id]?.caps||[];
const capN=c=>c.num!=null?`${c.vol!=null?`Vol. ${n1(c.vol)}, c`:'C'}ap. ${n1(c.num)}${c.ate?` a ${n1(c.ate)}`:''}`:c.vol!=null?`Volume ${n1(c.vol)}`:c.nome;
const capP=c=>c.visto?'Lido':c.pos>0&&c.dur?c.livro?`${Math.round(c.pos/c.dur*100)}%`:`Pág. ${c.pos+1} de ${c.dur}`:'';
/* por onde continuar no que esta no PC: ja leu tudo o que tem la, ou falta capitulo no meio? */
const lerDe=i=>{const v=D['caps/'+i.id],l=v?.caps||[];if(!l.length)return null;const a=l.find(c=>c.prox)||l[0],p=i.progress||0;return{a,acabou:v.acabou??!!a.visto,pulou:!v.acabou&&i.kind!=='novel'&&p>0&&a.num!=null&&a.num>Math.floor(p)+1&&!(a.pos>0)&&l.every(c=>c.num!=null)}};
const noSite=i=>/^https:\/\/([\w-]+\.)*mangadex\.org\//.test(link(i))?'no MangaDex':'no site';
function noPc(i){
  const k='caps/'+i.id,v=D[k],l=capsDe(i),pr=prox(i),cap=pr&&i.kind!=='novel'?n1(pr.n):'',site=(p,t)=>link(i)?`<button class="bt ${p?'p ':''}cheio" data-a="abre" data-id="${i.id}">${t&&cap?`Ler o capítulo ${cap} ${noSite(i)}`:`Abrir ${noSite(i)}`}</button>`:'',diz=(t,b='')=>`<section class="cx npc" role="status"><p>${t}</p>${b}</section>`;
  if(!l.length){
    if(i.pc&&Er[k])return diz(esc(Er[k]),'<button class="bt cheio" data-a="de-novo">Procurar de novo</button>')+site(1,1);
    if(!v){if(i.pc===undefined&&k in D)return site(1,1);return fora?diz('Ligue o PC para ler os capítulos que estão nele.')+site(0,1):diz('Procurando no seu PC…')+site(0,1)}
    if(v.fora?.n)return diz(`Os arquivos dessa obra são ${v.fora.tipos.join(' e ')}, e o leitor ainda não abre esse formato.`)+site(1,1);
    return(i.pc?diz('Não achei capítulos na pasta dessa obra no PC.'):'')+site(1,1);
  }
  const{a,acabou,pulou}=lerDe(i),n=l.indexOf(a),tudo=est['pc'+i.id],de=Math.max(0,Math.min(n-2,l.length-8)),ls=tudo||l.length<=8?l:l.slice(de,de+8),bt=p=>`<button class="bt ${p?'p ':''}cheio" data-a="ir" data-v="ler" data-id="${a.k}">${a.visto?'Reler':a.pos>0?'Continuar':'Ler'}: ${esc(capN(a))}</button>`;
  /* volume inteiro nao diz que capitulos traz: ai nao da para dizer qual falta */
  const sei=cap&&l.every(c=>c.num!=null),cima=acabou?diz(v.fora?.n?'Você já leu os capítulos do PC que abrem aqui.':sei?`Você já leu o que está no PC. O capítulo ${cap} não está lá.`:'Você já leu tudo o que está no PC.')+site(pr,sei):pulou?diz(`O capítulo ${cap} não está no PC. O próximo que está é o ${n1(a.num)}.`)+site(1,1)+bt(!link(i)):bt(1)+site(0);
  return`${cima}
  <section class="cx"><h2>No seu PC</h2><div class="lcs">${ls.map(c=>`<button data-a="ir" data-v="ler" data-id="${c.k}" class="${c.visto?'vi':''}" ${c===a&&!acabou?'aria-current="true"':''}><b>${esc(capN(c))}</b><small>${capP(c)||'&nbsp;'}</small></button>`).join('')}</div>${ls.length<l.length?`<button class="bt cheio" data-a="pctudo" data-id="${i.id}">Ver os ${l.length}</button>`:''}${v.fora?.n?`<p class="mu">Mais ${pl(v.fora.n,'arquivo','arquivos')} em ${v.fora.tipos.join(' e ')} ${v.fora.n===1?'não abre':'não abrem'} aqui.</p>`:''}${Er[k]?`<p class="mu">${esc(Er[k])}</p>`:''}</section>`;
}
A.pctudo=b=>{est['pc'+b.dataset.id]=1;desenha()};
T.ler=()=>`<div id="lt" class="lt"><header class="lb"><button class="rd" data-a="volta" aria-label="Voltar">${sv(I.volta)}</button><b id="ln"></b><button class="rd" id="lconf" data-a="lconf" aria-label="Ajustes da leitura">${sv(I.conf)}</button></header><div id="lm" tabindex="-1"><p class="lmsg" role="status">Abrindo…</p></div><footer class="lb"><button class="bt" data-a="lant">Anterior</button><button id="lp" class="lk" data-a="lind"></button><button class="bt" data-a="lprox">Próximo</button></footer></div>`;
let L=null,lV=0;
const M_=()=>$('#lm'),lQ=async()=>await caminho()==='ponte'?'leve':P.medida()?'menor':'';
/* do PC; sem ele, o que ficou guardado da ultima vez */
let lento=0;const doPc=u=>new Promise((ok,nao)=>{let fim=0;const sai=(f,v)=>{if(!fim){fim=1;f(v)}},g=()=>pede('GET','g/'+u).catch(()=>null),t=setTimeout(async()=>{const v=await g();if(v){lento=Date.now();sai(ok,v)}},fora||Date.now()-lento<20000?300:3000);
  setTimeout(()=>sai(nao,Object.assign(new Error('Não achei o seu PC. Veja se ele está ligado, com o Tsuzuku aberto.'),{fora:true})),25000);
  pede('GET','pc/'+u).then(v=>{clearTimeout(t);lento=0;sai(ok,v)},async e=>{clearTimeout(t);const v=e.fora&&await g();v?sai(ok,v):sai(nao,e)})});
function fechaLer(){if(L){lGuarda();L=null}lV++;P.acesa(false);document.documentElement.classList.remove('lendo')}
async function montaLer(k){
  const eu=++lV,vivo=()=>eu===lV&&!!$('#lt');document.documentElement.classList.add('lendo');P.acesa(true);lVeste();
  try{const r=await doPc('cap/'+k);if(!vivo())return;const caps=D['caps/'+r.item]?.caps||(await doPc('caps/'+r.item).catch(()=>null))?.caps||[];if(!vivo())return;
    const it=obras().find(x=>x.id===r.item);L={k,...r,caps,i:caps.findIndex(c=>c.k===k),livro:!!r.tams,longo:it&&it.kind!=='manga',q:await lQ(),pag:0,feitas:new Set,volta:[]};if(!vivo())return;
    if(!L.livro){$('[data-a=lant]').textContent='Cap. anterior';$('[data-a=lprox]').textContent='Próximo cap.'}$('#ln').textContent=`${capN(r)}${it?` · ${nomeO(it)}`:''}`;L.livro?lParte(Math.floor(Math.min(r.pos||0,r.tams.length-.001)),(r.pos||0)%1):lPaginas(Math.min(r.pos||0,r.n-1));
  }catch(e){if(vivo())lErro(e)}
}
const lErro=e=>{if(e.barrado)return removido();const m=M_();if(m)m.innerHTML=`<div class="lmsg"><p>${esc(e.message||'Não abriu.')}</p><button class="bt p" data-a="ldnv">Tentar de novo</button></div>`};
A.ldnv=()=>montaLer(pilha.at(-1).id);
/* ---- guardar onde parou ---- */
let lT;const lPos=()=>L.livro?{pos:L.sec+Math.min(.999,lFrac())}:{pag:L.pag};
async function lManda(k,b){const r=await manda('leu/'+k,b).catch(()=>null);if(!r)return;const m=r.marca;if(m){V.inicio=0;busca('inicio',1);if(m.num!=null)aviso(`Marquei o capítulo ${n1(m.num)}.`)}}
function lGuarda(feita){clearTimeout(lT);if(!L)return;const c=L.caps[L.i],b=lPos();if(c){c.pos=b.pos??b.pag;c.dur=L.livro?L.tams.length:L.n;if(L.livro?feita!=null&&feita+1>=L.tams.length:b.pag+1>=L.n)c.visto=true}for(const k in V)if(k.startsWith('caps/'))V[k]=0;return lManda(L.k,feita!=null?{...b,feita}:b)}
const lDepois=()=>{clearTimeout(lT);lT=setTimeout(lGuarda,1200)};
/* ---- paginas ---- */
const lRola=()=>lc.rola[L.longo?'longo':'manga']??L.longo,lDir=()=>!L.longo&&lc.dir!==false;
const lU=n=>`pc/pag/${L.k}/${n}${L.q?'?q='+L.q:''}`;
function lFim(){const p=L.caps[L.i+1];return`<div class="lfim"><p>Fim ${L.ate?'dos capítulos':L.num!=null?'do capítulo':'do volume'}</p>${p?`<button class="bt p" data-a="lprox">Próximo: ${esc(capN(p))}</button>`:'<p class="mu">Era o último que está no PC.</p>'}</div>`}
let lO=null;
function lPaginas(n){
  const m=M_();lO?.disconnect();L.pag=n;m.className=lRola()?'rola':'pag';
  if(!lRola())return lUma(n);
  m.innerHTML=[...Array(L.n)].map((_,i)=>`<img data-i="${i}" alt="Página ${i+1}">`).join('')+lFim();
  lO=new IntersectionObserver(l=>{for(const e of l)if(e.isIntersecting&&!e.target.src)e.target.src=lU(e.target.dataset.i)},{root:m,rootMargin:'1800px 0px'});
  for(const i of m.querySelectorAll('img')){i.onload=()=>i.classList.add('ok');i.onerror=()=>{i.classList.add('ruim')};lO.observe(i)}
  const v=m.querySelector(`[data-i="${n}"]`);if(n){for(let i=n;i>=Math.max(0,n-1);i--)m.querySelector(`[data-i="${i}"]`).src=lU(i);v.addEventListener('load',()=>{if(L?.pag===n)m.scrollTop=v.offsetTop},{once:true});m.scrollTop=v.offsetTop}else m.scrollTop=0;lConta();
}
const lPre=new Map;
function lUma(n){
  const m=M_();if(n>=L.n){L.pag=L.n-1;m.innerHTML=lFim();lConta();return}
  L.pag=n;m.classList.remove('z');const i=new Image;i.alt=`Página ${n+1}`;i.className='uma';i.onerror=()=>i.classList.add('ruim');i.src=lU(n);m.replaceChildren(i);m.scrollTo(0,0);lConta();lDepois();
  lPre.clear();for(let j=n+1;j<Math.min(L.n,n+4);j++){const x=new Image;x.src=lU(j);lPre.set(j,x)}
}
function lConta(){const e=$('#lp');if(!e||!L)return;e.textContent=L.livro?`${Math.round(lPct()*100)}%`:`${L.pag+1} de ${L.n}`;$('[data-a=lant]').disabled=L.livro?!L.sec&&L.i<=0:L.i<=0;$('[data-a=lprox]').disabled=L.livro?L.sec>=L.tams.length-1&&L.i>=L.caps.length-1:L.i<0||L.i>=L.caps.length-1}
const lTroca=d=>{const c=L&&L.caps[L.i+d];if(c){lGuarda();L=null;pilha.at(-1).id=c.k;desenha()}};
/* ---- texto ---- */
const lFrac=()=>{const m=M_(),h=m?m.scrollHeight-m.clientHeight:0;return h>4?Math.min(1,m.scrollTop/h):1},lPct=()=>{const t=L.tams.reduce((a,x)=>a+x,0)||1;return(L.tams.slice(0,L.sec).reduce((a,x)=>a+x,0)+L.tams[L.sec]*lFrac())/t};
const lAcha=a=>M_().querySelector(`[data-id="${CSS.escape(a)}"]`);
async function lParte(i,onde=0,anc=''){
  const eu=++lV,k=L.k;let r;try{r=await doPc(`parte/${k}/${i}`)}catch(e){if(eu===lV)lErro(e);return}if(eu!==lV||!L)return;
  L.sec=i;L.chegou=Date.now();const m=M_(),a=document.createElement('article');m.className='txt';const q=L.q?'&q='+L.q:'';
  a.append(r.html?limpaHtml(r.t,h=>/^data:image\/(png|jpe?g|gif|webp);/i.test(h)?h:/^[a-z][a-z0-9+.-]*:|^\/\//i.test(h)||!h?null:`pc/fig/${k}/${i}?h=${encodeURIComponent(h)}${q}`):limpaTxt(r.t));
  if(!r.html){const x=L.indice.find(x=>x.s===i);if(x){const h=document.createElement('h2');h.textContent=x.t;a.prepend(h)}}
  if(L.volta.length)a.insertAdjacentHTML('afterbegin','<button class="bt" data-a="lvolta">Voltar para onde eu estava</button>');
  const u=i>=L.tams.length-1,p=L.caps[L.i+1];a.insertAdjacentHTML('beforeend',u?lFim():'<div class="lfim"><button class="bt p" data-a="lprox">Continuar</button></div>');
  m.replaceChildren(a);const im=[...a.querySelectorAll('img')];im.forEach(x=>{x.loading='eager';x.onerror=()=>x.remove()});
  if(onde||anc)await Promise.race([Promise.all(im.map(x=>x.complete||new Promise(f=>{x.addEventListener('load',f);x.addEventListener('error',f)}))),new Promise(f=>setTimeout(f,2500))]);
  if(eu!==lV||!L)return;const z=anc&&lAcha(anc);m.scrollTop=z?z.offsetTop-70:onde*(m.scrollHeight-m.clientHeight);lConta();lDepois();
  /* deixa a parte seguinte guardada no celular */
  if(!u)pede('GET',`pc/parte/${k}/${i+1}`).catch(()=>{});
}
setInterval(()=>{const m=M_();if(L?.livro&&m&&!document.hidden&&Date.now()-L.chegou>5000&&m.scrollHeight<=m.clientHeight+80)lAcabou()},1000);
function lAcabou(){if(L.volta.length||L.feitas.has(L.sec))return;L.feitas.add(L.sec);lGuarda(L.sec)}
A.lprox=()=>{if(!L)return;if(!L.livro)return lTroca(1);lAcabou();L.sec<L.tams.length-1?lParte(L.sec+1):lTroca(1)};
A.lant=()=>{if(!L)return;if(!L.livro)return lTroca(-1);L.sec?lParte(L.sec-1):lTroca(-1)};
A.lvolta=()=>{const v=L.volta.pop();if(v)lParte(v[0],v[1])};
/* ---- janelas ---- */
const lJan=h=>{const d=$('#fo');d.innerHTML=`<div class="lj">${h}<button class="bt cheio" data-a="lfecha">Pronto</button></div>`;if(!d.open)d.showModal()};
A.lfecha=()=>$('#fo').close();
A.lind=()=>{if(!L)return;
  if(L.livro){let at=-1;L.indice.forEach((e,i)=>{if(e.s<=L.sec)at=i});lJan(`<h2>Índice</h2>${L.indice.length?`<div class="li">${L.indice.map((e,i)=>`<button data-a="lvai" data-n="${i}" style="padding-left:${12+Math.min(e.n,3)*14}px" ${i===at?'aria-current="true"':''}>${esc(e.t)}</button>`).join('')}</div>`:'<p class="mu">Este arquivo não tem índice.</p>'}`);$('#fo [aria-current]')?.scrollIntoView({block:'center'})}
  else lJan(`<h2>Ir para a página</h2><input type="range" id="lr" min="1" max="${L.n}" value="${L.pag+1}" aria-label="Página"><p class="mu" id="lrt">${L.pag+1} de ${L.n}</p>`)};
A.lvai=b=>{const e=L.indice[b.dataset.n];$('#fo').close();lParte(e.s,0,e.a)};
const lSeg=(k,l,v)=>`<div class="pils" role="group">${l.map(([x,t])=>`<button data-a="lcf" data-k="${k}" data-v="${x}" aria-pressed="${String(v)===x}">${t}</button>`).join('')}</div>`;
A.lconf=()=>{if(!L)return;lJan(`<h2>Ajustes da leitura</h2>`+(L.livro?`<p>Fundo</p>${lSeg('cor',[['escuro','Escuro'],['sepia','Sépia'],['claro','Claro']],lc.cor)}<p>Letra</p>${lSeg('letra',[['livro','De livro'],['simples','Simples']],lc.letra)}<p>Tamanho: <span id="ltam">${lc.tam}</span></p><input type="range" id="lrt2" min="14" max="32" value="${lc.tam}" aria-label="Tamanho da letra"><p>Entre linhas</p>${lSeg('linha',[['1.4','Menor'],['1.65','Médio'],['2','Maior']],lc.linha)}`
  :`<p>Como passar as páginas</p>${lSeg('rola',[['true','Rolagem'],['false','Uma por vez']],lRola())}${!lRola()&&!L.longo?`<p>Sentido</p>${lSeg('dir',[['true','Direita para esquerda'],['false','Esquerda para direita']],lDir())}`:''}<p class="mu">Toque duas vezes para aumentar a página. Um toque no meio mostra ou esconde os botões.</p>`))};
A.lcf=b=>{const{k,v}=b.dataset;if(k==='rola')lc.rola[L.longo?'longo':'manga']=v==='true';else if(k==='dir')lc.dir=v==='true';else lc[k]=k==='linha'?+v:v;lcG();const f=L.livro&&lFrac();lVeste();if(L.livro){const m=M_();m.scrollTop=f*(m.scrollHeight-m.clientHeight)}else lPaginas(L.pag);A.lconf()};
function lVeste(){const e=$('#lt');if(!e)return;e.dataset.cor=L?.livro===false?'escuro':lc.cor;e.dataset.letra=lc.letra;e.style.setProperty('--tam',lc.tam+'px');e.style.setProperty('--linha',lc.linha);P.cor(getComputedStyle(e).getPropertyValue('--lbg').trim(),e.dataset.cor!=='escuro')}
document.addEventListener('input',e=>{if(!L)return;if(e.target.id==='lr'){$('#lrt').textContent=`${e.target.value} de ${L.n}`}else if(e.target.id==='lrt2'){const m=M_(),f=lFrac();lc.tam=+e.target.value;$('#ltam').textContent=lc.tam;lcG();lVeste();m.scrollTop=f*(m.scrollHeight-m.clientHeight)}});
document.addEventListener('change',e=>{if(L&&e.target.id==='lr'){$('#fo').close();lPaginas(+e.target.value-1)}});
/* ---- dedos e rolagem ---- */
document.addEventListener('scroll',e=>{if(!L||e.target.id!=='lm')return;const m=e.target;
  if(L.livro){lConta();lDepois();if(m.scrollHeight>m.clientHeight+80&&m.scrollTop+m.clientHeight>=m.scrollHeight-60)lAcabou();return}
  if(!lRola())return;const y=m.scrollTop+m.clientHeight*.5;let a=L.pag;for(const i of m.querySelectorAll('img')){if(i.offsetTop<=y)a=+i.dataset.i;else break}if(m.scrollTop+m.clientHeight>=m.scrollHeight-120)a=L.n-1;if(a!==L.pag){L.pag=a;lConta();lDepois()}},true);
let lx=null,lq=0,lqT;
document.addEventListener('touchstart',e=>{lx=L&&e.target.closest?.('#lm')&&e.touches.length===1?[e.touches[0].clientX,e.touches[0].clientY,Date.now()]:null},{passive:true});
document.addEventListener('touchend',e=>{if(!lx||!L||L.livro||lRola()||M_().classList.contains('z'))return;const dx=e.changedTouches[0].clientX-lx[0],dy=e.changedTouches[0].clientY-lx[1];if(Math.abs(dx)>55&&Math.abs(dx)>Math.abs(dy)*1.6){lq=Date.now();lVira(dx<0!==lDir()?1:-1)}},{passive:true});
function lVira(d){const fim=!!M_().querySelector('.lfim');if(d>0){if(fim)return lTroca(1);lUma(L.pag+1);if(L.pag===L.n-1)lGuarda()}else if(fim)lUma(L.n-1);else if(L.pag)lUma(L.pag-1);else lTroca(-1)}
async function lLink(a){const d=await manda(`link/${L.k}/${L.sec}`,{h:a.dataset.h}).catch(()=>null);if(d?.s!=null&&L){L.volta.push([L.sec,lFrac()]);lParte(d.s,0,d.a)}}
document.addEventListener('click',e=>{
  if(!L||!e.target.closest('#lm')||e.target.closest('button')||Date.now()-lq<350)return;const l=e.target.closest('a[data-h]');if(l){e.preventDefault();return lLink(l)}
  const im=e.target.closest('img.ruim');if(im){im.classList.remove('ruim');const s=im.src;im.src='';im.src=s;return}
  const m=M_(),x=e.clientX,y=e.clientY;
  if(lqT&&!L.livro){/* dois toques: aumenta no ponto tocado */
    clearTimeout(lqT);lqT=0;const r=m.getBoundingClientRect(),fx=(m.scrollLeft+x-r.left)/m.scrollWidth,fy=(m.scrollTop+y-r.top)/m.scrollHeight;m.classList.toggle('z');m.scrollLeft=fx*m.scrollWidth-(x-r.left);m.scrollTop=fy*m.scrollHeight-(y-r.top);return}
  const um=()=>{lqT=0;if(!L)return;const f=x/innerWidth;if(!L.livro&&!lRola()&&!m.classList.contains('z')&&(f<.3||f>.7)&&!m.querySelector('.lfim'))return lVira((f>.7)!==lDir()?1:-1);$('#lt').classList.toggle('limpo')};
  if(L.livro)um();else lqT=setTimeout(um,260);
});
document.addEventListener('visibilitychange',()=>{if(document.hidden)lGuarda()});
