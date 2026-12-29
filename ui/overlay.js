'use strict';
let conf={},its=[],clis=[],mus=null,grv={},jt=null,painel=false,aba='inicio',ass=null,ag=[],aberto=true,bq='',ouv=[];
const ur=new Map(),figs=new Map();
const PG={inicio:'Início',clipes:'Clipes',ler:'Ler',musicas:'Músicas',buscar:'Buscar'};
const IC={play:'M4 2l10 6-10 6z',pause:'M3 2h4v12H3zM9 2h4v12H9z',prev:'M3 2h2v12H3zM14 2v12L6 8z',next:'M11 2h2v12h-2zM2 2l8 6-8 6z',mais:'M2 2h5v2H4v3H2zM9 2h5v5h-2V4H9zM2 9h2v3h3v2H2zM12 9h2v5H9v-2h3z',x:'M3.4 2 8 6.6 12.6 2 14 3.4 9.4 8l4.6 4.6-1.4 1.4L8 9.4 3.4 14 2 12.6 6.6 8 2 3.4z'};
const sv=(k,c='')=>`<svg viewBox="0 0 16 16" aria-hidden="true" class="${c}"><path d="${IC[k]}"/></svg>`;
const rd=(k,l,a,c='')=>`<button class="rd ${c}" data-a="${a}" aria-label="${l}" title="${l}">${sv(k)}</button>`;
const hora=()=>new Date().toLocaleTimeString('pt-BR',{hour:'2-digit',minute:'2-digit'});
const limpa=t=>(t||'').toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'');
/* "Double kill de Jhin aos 5:32": o minuto vai na linha de baixo */
function nomeC(c){
  const m=/^(.*) aos (\d+:\d\d)$/.exec(c.titulo||'');
  const s=c.seg?pl(Math.round(c.seg),'segundo','segundos'):'',d=new Date(c.ts*1000),hj=d.toDateString()===new Date().toDateString();
  const q=m?`aos ${m[2]}`:hj?`às ${d.toLocaleTimeString('pt-BR',{hour:'2-digit',minute:'2-digit'})}`:d.toLocaleDateString('pt-BR',{day:'numeric',month:'short'});
  return[m?m[1]:c.titulo||(c.tipo==='manual'?'Clipe pelo atalho':c.jogo),[q,s].filter(Boolean).join(', ')];
}
const quadroV=(n,x='')=>`<span class="vd" data-v="${n}">${x}</span>`;
const capaO=i=>{const u=i.cover||i.icon;return u?`<img class="cpo" src="${esc(u)}" alt="">`:`<span class="cpo sem">${esc(i.title)}</span>`};
function prox(i){
  if(i.kind==='filme')return'Filme';const p=proximo(i);if(!p)return'Em dia';
  const f=faltam(i);if(f===0)return'Em dia';
  return i.kind==='serie'?`T${p.season} · Ep. ${n1(p.progress)}`:`${read(i)?'Capítulo':'Episódio'} ${n1(p.progress)}`;
}
const pct=i=>{const t=i.total||i.latest;return t?Math.min(100,i.progress/t*100):0};
const obra=(i,b=true)=>`<button class="ob" data-a="obra" data-id="${i.id}">${capaO(i)}${b?`<div class="br"><i style="width:${pct(i)}%"></i></div>`:''}<div class="nm">${esc(i.nome_pt||i.title)}</div><div class="mute">${prox(i)}</div></button>`;
const linhaC=n=>{const[t,q]=nomeC(clis[n]);return`<button class="mn" data-a="ver" data-n="${n}">${quadroV(n,sv('play','tr'))}<div><div class="nm">${esc(t)}</div><div class="mute">${q}</div></div></button>`};
const and=()=>its.filter(i=>i.status==='andamento'&&i.kind!=='jogo'&&(i.link||i.local||read(i))).sort((a,b)=>(faltam(b)===0?0:1)-(faltam(a)===0?0:1)||b.updated-a.updated);
const musica=()=>mus?`${mus.cover?`<img src="${esc(mus.cover)}" alt="">`:'<span class="vz"></span>'}<div><b>${esc(mus.title)}</b><span class="mute">${esc(mus.artist||'')}</span></div>`:'<span class="vz" hidden></span><div><span class="mute">Nada tocando</span></div>';
const ctl=g=>mus?`${rd('prev','Anterior','m-prev')}${rd(mus.playing?'pause':'play',mus.playing?'Pausar':'Tocar','m-toggle',g?'c':'')}${rd('next','Próxima','m-next')}`:'';
const est=()=>`<span class="est ${grv.grava?'on':''}">${grv.grava?'Gravando':conf.grava==='1'?'Fora de partida':'Gravação desligada'}</span>`;
const clipar=()=>conf.grava==='1'?`<button class="bt p" data-a="clipar" ${grv.grava?'':'disabled'}>Clipar agora</button>`:'';
const marca=()=>`<div class="marca"><img src="icone.png" alt="">Tsuzuku</div>`;
const junto=()=>jt?`<section class="jt"><div class="nm">${esc(jt.titulo)}</div><label class="mute">Transparência <span id="tq">${jt.transparencia}%</span><input type="range" id="tr" min="0" max="80" step="5" value="${jt.transparencia}"></label><div class="linha"><button class="bt" data-a="canto">${jt.canto?'Pôr no meio':'Prender no canto'}</button><button class="bt" data-a="fjunto">Fechar</button></div></section>`:'';
function lateral(){
  const a=and().slice(0,3),h=clis.length?nomeC(clis[0]):null;
  return`<div class="lat"><header>${marca()}<span class="hora">${hora()}</span>${rd('mais','Painel completo','painel')}</header>
  <div class="top${h?'':' sem'}">${h?`${quadroV(0)}<div class="tx">${rd('play','Assistir ao clipe','ver','a')}<div><h2>${esc(h[0])}</h2><div>${h[1]}</div></div></div>`:''}</div>
  <div class="meio">${junto()}${clis.length>1?`<section style="display:grid;gap:12px">${[1,2].filter(n=>clis[n]).map(linhaC).join('')}</section>`:clis.length?'':'<p class="mute">Seus clipes aparecem aqui assim que você salvar o primeiro.</p>'}
  ${a.length?`<section><h3>Continuar de onde parou</h3><div class="tres">${a.map(i=>obra(i)).join('')}</div></section>`:''}</div>
  <div class="ms">${musica()}${ctl()}</div>
  <footer>${est()}${clipar()}</footer></div>`;
}
function novas(){
  const l=[];
  for(const i of and()){const f=faltam(i);if(f>0&&i.latest)l.push(`<div class="nv"><div><div class="nm">${read(i)?`Saiu o capítulo ${n1(i.latest)}`:`Saiu o episódio ${n1(i.latest)}`}</div><div class="mute">${esc(i.nome_pt||i.title)}</div></div><button class="bt" data-a="obra" data-id="${i.id}">${read(i)?'Ler':'Assistir'}</button></div>`);if(l.length===2)break}
  const am=new Date();am.setHours(24,0,0,0);
  for(const x of ag.filter(x=>x.at>seg()&&!LER.includes(x.kind)).slice(0,2-l.length)){const d=new Date(x.at*1000);l.push(`<div class="nv"><div><div class="nm">Episódio ${n1(x.num)} sai ${d<am?'hoje':d-am<864e5?'amanhã':d.toLocaleDateString('pt-BR',{weekday:'long'})}</div><div class="mute">${esc(x.title)}, às ${d.toLocaleTimeString('pt-BR',{hour:'2-digit',minute:'2-digit'})}</div></div></div>`)}
  return l.join('');
}
const P={
  inicio(){const a=and().slice(0,3),h=clis.length?nomeC(clis[0]):null;return`<div class="ini"><section>${h?`<div class="her">${quadroV(0)}<div class="tx">${rd('play','Assistir ao clipe','ver','a')}<div><h2 style="margin:0">${esc(h[0])}</h2><div>${h[1]}</div></div><button class="bt" data-a="corta" data-n="0">Cortar</button></div></div><div class="dois">${[1,2].filter(n=>clis[n]).map(linhaC).join('')}</div>`:'<h3>Clipes</h3><p class="mute">Seus clipes aparecem aqui assim que você salvar o primeiro.</p>'}</section>
    <section>${a.length?`<h3>Continuar de onde parou</h3><div class="tres">${a.map(i=>obra(i)).join('')}</div>`:'<h3>Continuar de onde parou</h3><p class="mute">O que você estiver lendo ou assistindo aparece aqui.</p>'}<div style="margin-top:22px">${junto()}${novas()}</div></section></div>`},
  clipes(){return clis.length?`<div class="gr v">${clis.slice(0,40).map((c,n)=>{const[t,q]=nomeC(c);return`<button class="ob" data-a="ver" data-n="${n}">${quadroV(n,sv('play','tr'))}<div class="nm">${esc(t)}</div><div class="mute">${esc(c.jogo)} · ${q}</div></button>`}).join('')}</div>`:'<p class="mute">Nenhum clipe ainda.</p>'},
  ler(){const l=its.filter(i=>read(i)&&i.status==='andamento').sort((a,b)=>(faltam(b)||0)-(faltam(a)||0)||b.updated-a.updated);return l.length?`<div class="gr">${l.map(i=>obra(i)).join('')}</div>`:'<p class="mute">Nada em andamento para ler.</p>'},
  musicas(){return ouv.length?`<h3>Mais ouvidas nos últimos 30 dias</h3><div class="gr">${ouv.slice(0,18).map(m=>`<div class="ob">${m.cover?`<img class="cpo" style="aspect-ratio:1" src="${esc(m.cover)}" alt="">`:`<span class="cpo sem" style="aspect-ratio:1">${esc(m.title)}</span>`}<div class="nm">${esc(m.title)}</div><div class="mute">${esc(m.artist||'')}</div></div>`).join('')}</div>`:'<p class="mute">Nenhuma música contada ainda.</p>'},
  buscar(){return`<input class="bs" id="bs" placeholder="Procurar na estante e nos clipes" aria-label="Procurar na estante e nos clipes" autocomplete="off" spellcheck="false" value="${esc(bq)}"><div id="br">${achados()}</div>`},
};
function achados(){
  const w=limpa(bq).split(/\s+/).filter(Boolean);if(!w.length)return'<p class="mute">Digite o nome de uma obra ou de um clipe.</p>';
  const o=its.filter(i=>i.kind!=='jogo'&&w.every(x=>limpa([i.title,i.alt,i.nome_pt,i.orig].join(' ')).includes(x))).slice(0,12),c=clis.map((c,n)=>[c,n]).filter(([c])=>w.every(x=>limpa(`${c.titulo||''} ${c.jogo}`).includes(x))).slice(0,8);
  return o.length||c.length?`${o.length?`<div class="gr">${o.map(i=>obra(i)).join('')}</div>`:''}${c.length?`<h3 style="margin-top:28px">Clipes</h3><div class="dois">${c.map(x=>linhaC(x[1])).join('')}</div>`:''}`:'<p class="mute">Não achei nada com esse nome.</p>';
}
const inteiro=()=>`<div class="pnl"><header>${marca()}<nav aria-label="Áreas do overlay">${Object.entries(PG).map(([k,t])=>`<button data-a="aba" data-v="${k}" ${k===aba?'aria-current="page"':''}>${t}</button>`).join('')}</nav><div class="fim"><span class="hora">${hora()}</span><button class="bt" data-a="barra">Só a barra</button><button class="bt" data-a="fecha">Voltar ao jogo</button></div></header>
  <main>${P[aba]()}</main><footer><div class="ms">${musica()}</div><div class="ctl">${ctl(true)}</div><div class="fim">${est()}${clipar()}</div></footer></div>`;
const vendo=()=>{const c=clis[ass],[t,q]=nomeC(c);return`<div class="ass"><video id="vid" controls autoplay src="${ur.get(c.path)||''}"></video><footer><div><div class="nm">${esc(t)}</div><span class="mute">${esc(c.jogo)}, ${q}</span></div><button class="bt" data-a="corta" data-n="${ass}">Cortar</button><button class="bt p" data-a="fver">Fechar</button></footer></div>`};
function pinta(){
  const f=document.activeElement?.id,y=$('.meio,main')?.scrollTop||0;
  $('#tela').innerHTML=(painel?inteiro():lateral())+(ass!=null&&clis[ass]?vendo():'');
  const m=$('.meio,main');if(m)m.scrollTop=y;if(f==='bs'){const b=$('#bs');b?.focus();b?.setSelectionRange(bq.length,bq.length)}
  quadros();
}
/* a miniatura pronta; se ainda nao tem (clipe de agora), um quadro do proprio video */
async function quadros(){
  for(const e of $$('.vd[data-v]')){
    const c=clis[e.dataset.v];if(!c||$('img,video',e))continue;
    try{
      if(!figs.has(c.path))figs.set(c.path,(await call('miniatura',{path:c.path}).catch(()=>null))?.img||null);
      const u=figs.get(c.path);if(!e.isConnected||$('img,video',e))continue;
      if(u){e.insertAdjacentHTML('afterbegin',`<img src="${esc(u)}" alt="">`);continue}
      const v=await video(c.path);if(e.isConnected&&!$('img,video',e))e.insertAdjacentHTML('afterbegin',`<video muted preload="metadata" src="${v}#t=${Math.max(.1,(c.seg||10)*.6)}"></video>`);
    }catch{}
  }
}
async function video(p){if(!ur.has(p))ur.set(p,await call('ov_video',{path:p}));return ur.get(p)}
async function modo(p){painel=p;await call('ov_painel',{sim:p});pinta()}
const A={
  painel:()=>modo(true),barra:()=>modo(false),fecha:()=>call('ov_fecha'),
  async aba(b){aba=b.dataset.v;if(aba==='musicas'&&!ouv.length){const n=seg();ouv=(await call('top',{from:n-30*86400,to:n+1})).tracks}pinta();if(aba==='buscar')$('#bs').focus()},
  async ver(b){const n=+(b.dataset.n||0);await video(clis[n].path);ass=n;if(!painel)await modo(true);else pinta();$('#vid')?.focus()},
  fver(){ass=null;pinta()},
  async corta(b){const c=clis[b.dataset.n||0],[t]=nomeC(c);ass=null;painel=false;await call('ov_corta',{path:c.path,nome:t,jogo:c.jogo});pinta()},
  async obra(b){aviso('Abrindo…');if(await call('ov_continua',{id:+b.dataset.id}))painel=false;$('#avisos').innerHTML='';pinta()},
  async clipar(){await call('grava_clipa');aviso('Salvando os últimos segundos…')},
  async canto(){jt=await call('ov_junto_muda',{canto:!jt.canto,fechar:false});pinta()},
  async fjunto(){jt=await call('ov_junto_muda',{fechar:true});pinta()},
  'm-prev':()=>md('prev'),'m-toggle':()=>md('toggle'),'m-next':()=>md('next'),
};
const md=c=>call('media_cmd',{player:mus.app,cmd:c});
document.addEventListener('click',e=>{const b=e.target.closest('[data-a]');if(b&&!b.disabled)tenta(()=>A[b.dataset.a](b))});
document.addEventListener('input',e=>{
  if(e.target.id==='tr'){const v=+e.target.value;$('#tq').textContent=v+'%';jt.transparencia=v;call('ov_junto_muda',{transparencia:v,fechar:false})}
  else if(e.target.id==='bs'){bq=e.target.value;$('#br').innerHTML=achados();quadros()}
});
document.addEventListener('keydown',e=>{if(e.key!=='Escape')return;if(ass!=null)A.fver();else tenta(A.fecha)});
async function carrega(){
  const n=seg();
  [conf,its,mus,grv,jt,ag]=await Promise.all([call('settings'),call('items'),call('now_playing').catch(()=>null),call('grava_estado'),call('ov_junto'),call('agenda',{from:n,to:n+7*86400}).catch(()=>[])]);
  document.documentElement.dataset.tema=conf.tema==='img'?'':conf.tema||'';
  if(conf.cores)try{const o=JSON.parse(conf.cores);for(const k in o)if(k!=='claro')document.documentElement.style.setProperty('--'+k,o[k])}catch{}
}
const leC=async()=>{clis=(await call('clipes').catch(()=>({clipes:[]}))).clipes.filter(c=>c.tipo!=='talvez').sort((a,b)=>b.ts-a.ts)};
(async()=>{
  const L=(n,f)=>window.__TAURI__.event.listen(n,e=>{if(aberto)tenta(()=>f(e.payload))});
  await tenta(carrega);pinta();call('ov_pronto');
  await tenta(leC);pinta();
  window.__TAURI__.event.listen('ov_fecha',()=>{aberto=false;ass=null;painel=false;$('#tela').innerHTML=''});
  window.__TAURI__.event.listen('ov_abre',()=>tenta(async()=>{aberto=true;pinta();await carrega();pinta();await leC();pinta()}));
  L('now',m=>{const k=x=>x?[x.title,x.artist,x.playing,!!x.cover].join('|'):'',t=k(mus)!==k(m);mus=m;if(t&&ass==null)pinta()});
  L('gravando',g=>{const t=g.grava!==grv.grava;grv=g;if(t&&ass==null)pinta()});
  L('ov_junto',j=>{jt=j;painel=false;pinta()});
  L('clipou',async c=>{if(c.erro)throw c.erro;aviso('Clipe salvo.');await leC();if(ass==null)pinta()});
  L('changed',async()=>{its=await call('items');jt=await call('ov_junto');if(ass==null&&document.activeElement?.id!=='tr')pinta()});
  setInterval(()=>{if(aberto)$$('.hora').forEach(e=>e.textContent=hora())},5000);
})();
