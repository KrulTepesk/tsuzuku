'use strict';
/* os visuais: a mesma tela Hoje, com os mesmos dados, montada de um jeito em cada um. As cores, as letras e o lugar de cada parte ficam em v/NOME.css, carregado só quando a pessoa escolhe */
const VIS={'':{n:'Clássico',d:'O de sempre'},cinema:{n:'Cinema',d:'A arte da obra na tela toda',menu:1,tira:1},vitrine:{n:'Vitrine',d:'Só as capas, uma de cada vez',menu:1,tira:1},rpg:{n:'RPG',d:'Jogo antigo, em pixel'},ceu:{n:'Céu',d:'Papel de parede e vidro',menu:1},comando:{n:'Comando',d:'Tudo de uma vez, em lista'},manga:{n:'Mangá',d:'Preto e branco, em quadros',claro:1},blocos:{n:'Blocos',d:'Claro e colorido',claro:1,menu:1},neon:{n:'Rua neon',d:'Letreiros na chuva',menu:1},estante:{n:'Estante',d:'Madeira, livros e gavetas',menu:1},caderno:{n:'Caderno',d:'Fotos coladas e letra de mão',claro:1,menu:1}};
const vis=()=>conf.visual&&VIS[conf.visual]?conf.visual:'';
/* o arquivo entra antes de a tela mudar, para não piscar sem estilo */
function poeVisual(){
  const v=vis(),h=document.documentElement;let l=$('#vcss');h.classList.add('app');
  if((l?.dataset.v||'')===v)return Promise.resolve();
  if(!v){l.remove();delete h.dataset.v;return Promise.resolve()}
  return new Promise(ok=>{const n=document.createElement('link');n.rel='stylesheet';n.dataset.v=v;n.href=`v/${v}.css`;const fim=()=>{l?.remove();n.id='vcss';h.dataset.v=v;ok()};n.onload=fim;n.onerror=fim;document.head.append(n)});
}
const VIC={hoje:'M4 11l8-7 8 7v9h-5v-6H9v6H4z',animes:'M4 5h16v12H4zM9 21h6M10 8.500v5l4.500-2.500z',series:'M3 5h18v12H3zM8 21h8',filmes:'M4 5h16v14H4zM8 5v14M16 5v14M4 12h16',mangas:'M12 6C9 4 6 4 3 5v14c3-1 6-1 9 1 3-2 6-2 9-1V5c-3-1-6-1-9 1zM12 6v14',jogos:'M7 8h10a4 4 0 0 1 4 4l-1 5c-.5 2-3 2-4 0l-1-2H9l-1 2c-1 2-3.500 2-4 0l-1-5a4 4 0 0 1 4-4zM8 10.500v3M6.500 12h3M16 12h.01',lol:'M12 3l8 4v6c0 4-3.500 7-8 8-4.500-1-8-4-8-8V7zM9.500 8v8H15',descobrir:'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM15.500 8.500l-2 5-5 2 2-5z',clipes:'M4 8h16v12H4zM4 8l3-4M10 8l3-4M16 8l3-4M10 11.500v5l4.500-2.500z',listas:'M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01',musicas:'M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z',rotina:'M5 4h14v16H5zM9 12l2 2 4-4M9 4V2M15 4V2',retro:'M5 20V10M12 20V4M19 20v-7',ajustes:'M4 7h9M17 7h3M4 17h3M11 17h9M15 4.500v5M9 14.500v5',mais:'M5 12h.01M12 12h.01M19 12h.01'};
const vIc=k=>`<svg class="nic" viewBox="0 0 24 24" aria-hidden="true"><path d="${VIC[k]||VIC.mais}"/></svg>`;

/* ---------- o menu: o que não cabe vai para "Mais" ---------- */
function cabeNav(){
  const n=$('#nav'),m=$('#nmais'),q=$('#mais');if(!m)return;q.hidden=true;
  const b=$$('button:not(#nmais)',n);b.forEach(x=>x.hidden=false);m.hidden=true;
  const cheio=()=>n.scrollWidth>n.clientWidth+1||n.scrollHeight>n.clientHeight+1;
  if(!VIS[vis()].menu||!cheio()){m.removeAttribute('aria-current');return}
  m.hidden=false;let k=b.length;while(k>1&&cheio())b[--k].hidden=true;
  const fora=b.slice(k);m.toggleAttribute('aria-current',fora.some(x=>x.hasAttribute('aria-current')));
  q.innerHTML=fora.map(x=>x.outerHTML.replace(' hidden=""','')).join('');
}
function abreMais(b){
  const q=$('#mais');if(!q.hidden){q.hidden=true;return}
  q.hidden=false;const r=b.getBoundingClientRect(),w=q.offsetWidth,h=q.offsetHeight;
  q.style.left=Math.max(10,Math.min(innerWidth-w-10,r.width<innerWidth/3&&r.left>innerWidth/2?r.right-w:r.left))+'px';
  q.style.top=(r.bottom+8+h<innerHeight?r.bottom+8:Math.max(10,r.top-h-8))+'px';$('button',q)?.focus();
}
document.addEventListener('click',e=>{if(!e.target.closest('#nmais'))$('#mais').hidden=true});
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&!$('#mais').hidden){$('#mais').hidden=true;$('#nmais')?.focus()}});
let cabT=0;addEventListener('resize',()=>{cancelAnimationFrame(cabT);cabT=requestAnimationFrame(cabeNav)});

/* ---------- o que vem de outros lugares: LoL, clipes e a arte larga ---------- */
let vx={t:0,lol:undefined,indo:false},vsel=0;const arteC=new Map();
async function vExtra(){
  if(vx.indo||Date.now()-vx.t<6e4)return;vx.indo=true;
  try{
    const[l,c]=await Promise.all([window.lolHoje?window.lolHoje().catch(()=>null):null,call('clipes').catch(()=>null)]);
    const antes=JSON.stringify([vx.lol,vClipe()?.[0]?.path]);vx.lol=l;if(c&&pag!=='clipes'&&pag!=='jogo')cl=c;vx.t=Date.now();
    if(vis()&&!parada()&&antes!==JSON.stringify([vx.lol,vClipe()?.[0]?.path])){if(pag==='hoje')await render();else vTira()}
  }finally{vx.indo=false}
}
function vClipe(){let r=null;cl.clipes.forEach((c,n)=>{if(c.tipo!=='talvez'&&(!r||c.ts>r[0].ts))r=[c,n]});return r}
/* a arte larga chega depois; enquanto isso, e quando a fonte não tem, fica a capa desfocada */
async function vArte(i){
  if(!i||arteC.has(i.id))return;arteC.set(i.id,'');let u=null;try{u=await call('obra_arte',{id:i.id})}catch{setTimeout(()=>arteC.delete(i.id),6e5)}
  if(!u)return;const m=new Image();m.onload=()=>{if(m.naturalWidth<700)return;arteC.set(i.id,u);const e=$(`.vh-arte[data-id="${i.id}"]`);if(e)e.outerHTML=vArteH(i)};m.src=u;
}
const vArteH=i=>{const u=i&&arteC.get(i.id);return`<div class="vh-arte ${u?'':'borra'}" ${i?`data-id="${i.id}"`:''} aria-hidden="true">${u||i?.cover?`<img src="${esc(u||i.cover)}" alt="">`:''}</div>`};

/* ---------- as partes da tela Hoje ---------- */
function vPct(i){
  if(i.kind==='jogo'||i.kind==='filme')return null;
  if(i.kind==='serie'){const s=seasons(i),k=Object.keys(s),t=k.reduce((a,x)=>a+s[x],0);return t?Math.min(100,(k.reduce((a,x)=>+x<i.season?a+s[x]:a,0)+i.progress)/t*100):null}
  const t=i.total||i.latest;return t?Math.min(100,i.progress/t*100):null;
}
const vFicha=i=>i.kind==='jogo'?'pjogo':'ficha';
const vOnde=i=>i.kind==='jogo'?i.played>=60?`${dur(i.played)} de jogo`:'Ainda sem horas':i.kind==='filme'?i.minutes?`Dura ${dur(i.minutes*60)}`:'Filme':i.kind==='serie'?`Temporada ${i.season}, episódio ${n1(i.progress)}`:`${read(i)?'Capítulo':'Episódio'} ${n1(i.progress)}${i.total?` de ${n1(i.total)}`:''}`;
/* o tamanho do título cai conforme o nome cresce */
const vTam=t=>{const n=t.length,p=Math.max(...t.split(/\s+/).map(x=>x.length));return Math.min(n<=14?1:n<=22?.76:n<=34?.58:n<=52?.46:.36,p>8?9/p:1).toFixed(2)};
const vCapa=i=>vis()==='rpg'&&i.cover?`<span class="capa"><canvas class="px" width="40" height="40" data-s="${esc(i.cover)}"></canvas></span>`:`<span class="capa">${capa(i)}</span>`;
function vCartao(i,n,cls='',a=''){
  const p=vPct(i),f=faltam(i)>0;
  return`<button class="vc k-${i.kind} ${f?'tnv':''} ${cls}" ${a||`data-a="${vFicha(i)}" data-id="${i.id}"`}>${vCapa(i)}<span class="vd"><b class="vt">${esc(i.title)}</b><span class="vtp">${KIND[i.kind]}</span><span class="vs">${esc(vOnde(i))}</span><span class="vx">${esc(extra(i))}</span>${p==null?'':`<span class="vbr" style="--p:${p.toFixed(1)}%"><i></i></span>`}</span></button>`;
}
function vHeroi(i,pr){
  if(!i)return`<section class="vh-her" style="--f:.6"><h1>Nada em andamento</h1><p class="vh-sub">Abra algo da estante e marque o primeiro episódio ou capítulo.</p><div class="linha"><button class="bt p" data-a="pag" data-v="descobrir">Descobrir</button></div></section>`;
  const loc=pr.find(x=>x.id===i.id),px=i.kind!=='jogo'&&proximo(i),nv=faltam(i);
  const vai_=loc?`<button class="bt p" data-a="tocar" data-id="${i.id}" data-v="${esc(loc.path)}">${VPLAY}${read(i)?'Ler':'Assistir'}</button>`:abrivel(i)?`<button class="bt p" data-a="ir" data-id="${i.id}">${VPLAY}${irPara(i)}</button>`:`<button class="bt p" data-a="${vFicha(i)}" data-id="${i.id}">Abrir</button>`;
  return`<section class="vh-her k-${i.kind}" style="--f:${vTam(i.title)}"><button class="vh-capa" data-a="${vFicha(i)}" data-id="${i.id}" aria-label="${esc(i.title)}">${`<span class="capa">${capa(i)}</span>`}</button><div class="vh-tx"><h1>${esc(i.title)}</h1><p class="vh-sub">${esc(vOnde(i))}${i.kind==='jogo'?'':`<span class="vh-ex">${nv>0?', ':'. '}${esc(nv>0?extra(i).replace(/^F/,'f'):extra(i))}</span>`}</p>
    <div class="linha">${vai_}${px?`<button class="bt" data-a="mais" data-id="${i.id}">${i.kind==='filme'?'Já vi':`Marcar o ${read(i)?'cap.':'ep.'} ${n1(px.progress)}`}</button>`:''}${loc||abrivel(i)?`<button class="lk vh-fi" data-a="${vFicha(i)}" data-id="${i.id}">Abrir a ficha</button>`:''}</div></div></section>`;
}
const VPLAY='<svg class="vpl" viewBox="0 0 16 16" aria-hidden="true"><path d="M3 1l11 7-11 7z"/></svg>';
function vLol(){
  const l=vx.lol;
  if(!l)return`<section class="vh-lol vz"><button class="vl-t" data-a="pag" data-v="lol">League of Legends</button><p class="vl-r">${l===undefined?'Carregando…':'Ligue a sua conta para ver o elo e as partidas aqui.'}</p></section>`;
  const v=l.f.filter(x=>x.w).length,D_=l.f.map(x=>x.d),mx=Math.max(4,...D_),W=300,H=70;
  return`<section class="vh-lol"><button class="vl-t" data-a="pag" data-v="lol">${esc(l.elo||'League of Legends')}</button>${l.pdl!=null?`<span class="vl-p num">${l.pdl} PdL</span><span class="vl-b" style="--p:${Math.min(100,l.pdl)}%"><i></i></span>`:''}
  ${l.f.length?`<div class="vl-f" aria-hidden="true">${l.f.map(x=>`<i class="${x.w?'w':''}"></i>`).join('')}</div><p class="vl-r">${pl(v,'vitória','vitórias')} nas últimas ${l.f.length}</p>
  <div class="vl-g"><small>Mortes por partida</small><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="Mortes nas últimas ${l.f.length} partidas: ${D_.join(', ')}"><path d="M${D_.map((d,n)=>`${(n/Math.max(1,D_.length-1)*W).toFixed(1)} ${(H-4-d/mx*(H-8)).toFixed(1)}`).join('L')}" fill="none" vector-effect="non-scaling-stroke"/></svg></div>`:'<p class="vl-r">Ainda sem partidas.</p>'}${l.meta?`<p class="vl-m">Meta: ${esc(l.meta.charAt(0).toLowerCase()+l.meta.slice(1))}</p>`:''}</section>`;
}
function vProx(ag){
  const a=seg(),l=ag.filter(e=>e.at>a-3600&&!(e.kind==='serie'?e.season<e.cur_s||e.season===e.cur_s&&e.num<=e.progress:e.num<=e.progress)).sort((x,y)=>x.at-y.at).slice(0,4);
  return`<section class="vh-pro"><h2>Próximos</h2>${l.length?`<ul>${l.map(e=>`<li><button data-a="ficha" data-id="${e.item}"><b>${cap(quando(e.at).replace(', ',' às '))}</b><span>${esc(e.title)}, ${LER.includes(e.kind)?'cap.':'ep.'} ${n1(e.num)}</span></button></li>`).join('')}</ul>`:'<p>Nada marcado para os próximos dias.</p>'}</section>`;
}
function vCli(ss){
  const c=vClipe(),novos=ss?.clipes&&ss.fim>seg()-43200;
  if(!c)return`<section class="vh-cli vz"><button class="vl-t" data-a="pag" data-v="clipes">Clipes</button><p>Nenhum clipe por enquanto.</p></section>`;
  return`<section class="vh-cli"><button class="cv" data-a="clip" data-n="${c[1]}" aria-label="Assistir ao último clipe"><span class="cm" data-m="${c[1]}">${glifo("filme")}</span><span class="cd num"></span></button><div><button class="vl-t" ${novos?'data-a="sessao"':'data-a="pag" data-v="clipes"'}>${novos?pl(ss.clipes,'clipe novo','clipes novos'):'Último clipe'}</button><p>${esc(c[0].jogo)}, ${esc(dataC(c[0].ts).replace(/^[A-ZÀ-Ú]/,x=>x.toLowerCase()))}</p></div></section>`;
}
const vHora=()=>new Date().toLocaleTimeString('pt-BR',{hour:'2-digit',minute:'2-digit'});
const vLomb=()=>{const l=itens.filter(i=>i.status==='completo').sort((a,b)=>(b.fav||0)-(a.fav||0)||(b.score||0)-(a.score||0)).slice(0,16);return l.length?`<div class="vh-lom" aria-label="Terminados">${l.map((i,n)=>`<button class="lb${n%8}" data-a="${vFicha(i)}" data-id="${i.id}" title="${esc(i.title)}"><span>${esc(i.title.length>26?i.title.slice(0,24).trim()+'…':i.title)}</span></button>`).join('')}</div>`:''};
let tiraD=null;
/* a tira de baixo, em Cinema e Vitrine: aparece em todas as abas */
function vTira(){
  const e=$('#extra');if(!VIS[vis()].tira){if(e.firstChild)e.innerHTML='';return}
  if(!tiraD)return;const n=document.createElement('div');n.innerHTML=vProx(tiraD.ag)+vLol()+vCli(tiraD.ss);casa(e,n);$$('.cm',e).forEach(x=>{olho2.unobserve(x);olho2.observe(x)});
}
function vHoje(d){
  const v=vis(),t=VIS[v].tira;tiraD=d;setTimeout(vTira);setTimeout(()=>tenta(vExtra),60);
  const A=d.and,n=A.length;vsel=n?(vsel%n+n)%n:0;const i=A[v==='vitrine'?vsel:0];if(v==='cinema'||v==='manga')vArte(i);
  let con;
  if(v==='vitrine')con=(n>4?[-2,-1,0,1,2]:n>2?[-1,0,1]:n===2?[0,1]:n?[0]:[]).map(k=>{const x=A[(vsel+k+n*2)%n];return k?vCartao(x,k,`p${Math.abs(k)}`,`data-a="vpoe" data-v="${(vsel+k+n*2)%n}"`):vCartao(x,0,'p0')}).join('');
  else con=A.slice(1).map((x,k)=>vCartao(x,k)).join('');
  const av=[d.pend.length?`<button class="lk" data-a="pag" data-v="rotina">${pl(d.pend.length,'tarefa da rotina pendente','tarefas da rotina pendentes')}</button>`:'',d.gr.length?`<button class="lk" data-a="pag" data-v="descobrir">${esc(d.gr[0].title)} de graça na Epic Games, até ${quando(d.gr[0].fim)}</button>`:'',d.ss?.clipes&&d.ss.fim>seg()-43200?`<button class="lk" data-a="sessao">${pl(d.ss.clipes,'clipe novo','clipes novos')} de ${esc(d.ss.titulo)}, da última sessão</button>`:'','<button class="lk" data-a="pag" data-v="historico">Histórico</button>'].filter(Boolean);
  return`<div class="vbus">${gBarra()}</div><div id="hj" ${gq.trim()?'hidden':''}><div class="vh ${n>1?'':'so'}">
    ${['cinema','vitrine','manga'].includes(v)?vArteH(v==='vitrine'?{...i,id:0}:i):''}
    <section class="vh-rel"><b class="vhora num">${vHora()}</b><span>${d.data.replace("-feira","")}</span></section>
    ${vHeroi(i,d.pr)}${con?`<section class="vh-con" aria-label="Continuar"><h2>Continuar</h2><div class="vcs">${con}</div></section>`:''}${v==='estante'?vLomb():''}
    ${t?'':vLol()+(v==='comando'?`<section class="vh-sem">${semana(d.dias,d.ag)}</section>`:vProx(d.ag))+vCli(d.ss)}</div>
    <div class="vr"><p class="vav">${av.join('')}</p>${d.pr.length?`<h2>Baixado para ver</h2><div class="fila">${d.pr.map(livroPc).join('')}</div>`:''}${v==='comando'?'':semana(d.dias,d.ag)}${sorteioH()}</div></div>`;
}
/* depois que a tela entrou: as capas em pixel e a cor do cabeçalho */
function vDepois(){
  $$('canvas.px').forEach(c=>{if(c._s===c.dataset.s)return;c._s=c.dataset.s;const m=new Image();m.onload=()=>{const x=c.getContext('2d'),w=m.naturalWidth,h=m.naturalHeight,l=Math.min(w,h);x.imageSmoothingQuality='high';x.drawImage(m,(w-l)/2,Math.max(0,(h-l)*.38),l,l,0,0,40,40)};m.src=c.dataset.s});
  if(vis()&&pag!=='hoje'&&!tiraD&&VIS[vis()].tira)tenta(async()=>{tiraD=await dadosHoje();vTira();await vExtra()});
}
$('#main').addEventListener('scroll',()=>document.documentElement.classList.toggle('rolou',$('#main').scrollTop>30),{passive:true});
document.addEventListener('keydown',e=>{if(vis()!=='vitrine'||pag!=='hoje'||$('#dlg').open||e.target.matches('input,select,textarea')||!/^Arrow(Left|Right)$/.test(e.key))return;e.preventDefault();vsel+=e.key==='ArrowRight'?1:-1;tenta(render)});
setInterval(()=>{if(!vis()||parada())return;const h=vHora();$$('.vhora').forEach(e=>{if(e.textContent!==h)e.textContent=h})},5000);
Object.assign(A,{
  vpoe(b){vsel=+b.dataset.v;return render()},
  vmais:abreMais,
  async lupa(){if(pag!=='hoje')await vai('hoje');$('#g-q')?.focus()},
  async visual(b){
    conf.visual=b.dataset.v;await call('set_setting',{k:'visual',v:conf.visual});await poeVisual();tema();vsel=0;vx.t=0;tiraD=null;navega();await render();vTira();
    if(VIS[vis()].tira){tiraD=await dadosHoje();vTira();await vExtra()}
  },
});
const visualH=()=>`<div class="viss">${Object.entries(VIS).map(([k,x])=>`<button data-a="visual" data-v="${k}" aria-pressed="${k===vis()}"><img src="v/mini/${k||'classico'}.jpg" alt=""><b>${x.n}</b><span>${x.d}</span></button>`).join('')}</div>`;
