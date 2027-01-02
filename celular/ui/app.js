/* O Tsuzuku no celular. Tudo vem do PC por "pc/..."; "g/..." e a ultima resposta guardada, para abrir na hora. */
const $=(s,e=document)=>e.querySelector(s),$$=(s,e=document)=>[...e.querySelectorAll(s)];
const esc=s=>String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const n1=x=>Number(x||0).toLocaleString('pt-BR',{maximumFractionDigits:1}),pl=(n,s,p)=>`${n1(n)} ${Number(n)===1?s:p}`;
/* o lado Android; no navegador (testes) faz o possivel */
const And=window.Ponte,P={medida:()=>And?And.medida():false,abrir:u=>And?And.abrir(u):window.open(u),escanear:()=>And?And.escanear():foiLido(prompt('Código')||''),enviar:(a,n)=>And&&And.enviar(a,n),salvar:(a,n)=>And?And.salvar(a,n):'',cor:(c,claro)=>And&&And.cor(c,claro),nome:()=>And?And.nome():'Navegador',sair:()=>And&&And.sair(),atualizar:()=>And&&And.atualizar(),versao:()=>And?And.versao():'teste',gira:x=>And&&And.gira(x),acesa:x=>And&&And.acesa&&And.acesa(x)};
const I={busca:'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM16.500 16.500 21 21',volta:'M15 5l-7 7 7 7',vai:'M9 5l7 7-7 7',star:'M12 3l2.700 5.800 6.300.7-4.700 4.300 1.300 6.200-5.600-3.200L6.400 20l1.300-6.200L3 9.500l6.300-.7z',baixa:'M12 4v11M7 10.500l5 5 5-5M5 20h14',envia:'M4 12v7h16v-7M12 15V4M8 7.500 12 4l4 3.500',cad:'M6 11h12v9H6zM8.500 11V8a3.500 3.500 0 0 1 7 0v3',menos:'M6 12h12',mais:'M6 12h12M12 6v12',pc:'M3 5h18v11H3zM9 20h6M12 16v4',cel:'M7 3h10v18H7zM11 18h2',cheia:'M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5',conf:'M4 7h9M17 7h3M4 17h3M11 17h9M15 4.500v5M9 14.500v5',x:'M5 5l14 14M19 5 5 19',qr:'M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h2v2h-2zM18 18h2v2h-2z'},PLAY='M6 3v18l15-9z',PAUSA='M6 4h4v16H6zM14 4h4v16h-4z';
const sv=(d,s=22,f=0)=>`<svg width="${s}" height="${s}" viewBox="0 0 24 24" aria-hidden="true"><path d="${d}" ${f?'fill="currentColor"':'fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"'}/></svg>`;
const NAV=[['inicio','Início','M3 11.500 12 4l9 7.500V20h-6v-6H9v6H3z'],['clipes','Clipes','M3 5h18v14H3zM10 9v6l5-3z'],['estante','Estante','M4 4h5v16H4zM9 4h5v16H9zM15 5l4-1 3 15-4 1z'],['jogos','Jogos','M7 7h10a5 5 0 0 1 5 5v2a3.500 3.500 0 0 1-6.500 1.500h-7A3.500 3.500 0 0 1 2 14v-2a5 5 0 0 1 5-5zM7 10v4M5 12h4M16 11h.01M18 13h.01'],['musicas','Músicas','M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z']];
let avT;function aviso(t){$('#av').innerHTML=`<div>${esc(t)}</div>`;clearTimeout(avT);avT=setTimeout(()=>$('#av').innerHTML='',4200)}

/* ---------- falar com o PC ---------- */
const D={},V={},Er={};let fora=false,pcNome='';
async function pede(m,u,b){
  const r=await fetch(u,{method:m,headers:b?{'Content-Type':'application/json'}:{},body:b?JSON.stringify(b):undefined}),v=await r.json().catch(()=>null);
  if(r.ok)return v;const e=new Error(v?.erro||'Não deu certo. Tente de novo.');Object.assign(e,v||{},{code:r.status});throw e;
}
const manda=(u,b)=>pede('POST','pc/'+u,b||{});
/* mostra o que esta guardado e troca quando a resposta nova chega */
async function busca(k,forca){
  if(!(k in D)){const g=await pede('GET','g/'+k).catch(()=>null);if(g&&!(k in D)){D[k]=g;V[k]=0;pinta(k)}}
  if(!forca&&V[k]&&Date.now()-V[k]<20000)return D[k];
  if(busca.vai?.[k])return busca.vai[k];(busca.vai??={})[k]=(async()=>{
    try{const v=await pede('GET','pc/'+k),mudou=k in Er||JSON.stringify(v)!==JSON.stringify(D[k]);delete Er[k];D[k]=v;V[k]=Date.now();const era=fora;fora=false;if(mudou||era)pinta(k)}
    catch(e){if(e.barrado)return removido();if(e.fora&&!fora){fora=true;pinta('*')}else if(!e.fora&&(!(k in D)||Er[k]!==e.message)){Er[k]=e.message;D[k]??=null;pinta(k)}}
    finally{delete busca.vai[k]}return D[k]})();return busca.vai[k];
}
async function tenta(f){try{return await f()}catch(e){if(e.barrado)return removido();if(e.fora)fora=true;aviso(e.message||'Não deu certo.')}}
let saindo=false;async function removido(){if(saindo)return;saindo=true;await pede('POST','l/sair',{avisa:false}).catch(()=>{});for(const k in D)delete D[k];for(const k in Er)delete Er[k];soltaLeves();saindo=false;pilha.length=0;ent={passo:'ler',erro:'Este celular foi removido no PC, ou a senha mudou. Leia o código de novo para entrar.'};vai('entrar',null,1)}

/* ---------- as obras ---------- */
const LER=['manga','manhua','manhwa','novel'],le=i=>LER.includes(i.kind),nomeO=i=>i.nome_pt||i.title,obras=()=>(D.inicio?.itens||[]).filter(i=>i.kind!=='jogo');
const temps=i=>{try{return JSON.parse(i.seasons||'{}')}catch{return{}}};
function prox(i){const p=i.progress||0;if(i.kind==='filme')return p<1?{n:1}:null;if(i.kind==='serie'){const t=temps(i),s=i.season||1;if(t[s]>0&&p>=t[s])return t[s+1]!==undefined?{s:s+1,n:1}:null;return{s,n:Math.floor(p)+1}}return i.total>0&&p>=i.total?null:{n:Math.floor(p)+1}}
const proxT=i=>{const p=prox(i);if(!p)return'Em dia';if(i.kind==='filme')return'Filme';if(i.kind==='serie')return`T${p.s}, ep. ${n1(p.n)}`;return`${le(i)?'Capítulo':'Episódio'} ${n1(p.n)}${i.total>0?` de ${n1(i.total)}`:''}`};
const curto=i=>proxT(i).replace('Capítulo','Cap.').replace('Episódio','Ep.').replace(/ de .*/,'');
const faltam=i=>{if(i.kind==='serie')return i.latest_s===i.season&&i.latest>(i.progress||0)?Math.floor(i.latest-(i.progress||0)):0;return i.latest>0&&i.kind!=='filme'?Math.max(0,Math.floor(i.latest-(i.progress||0))):0};
const vendo=()=>obras().filter(i=>i.status==='andamento').sort((a,b)=>b.updated-a.updated);
const tempo=s=>{s=Math.round(s||0);const h=Math.floor(s/3600),m=Math.floor(s%3600/60);return h?`${n1(h)}h${m&&h<100?' '+String(m).padStart(2,'0'):''}`:`${m} min`};
const relog=s=>`${Math.floor(s/60)}:${String(Math.floor(s%60)).padStart(2,'0')}`;
function quando(t){const d=new Date(t*1000),h=new Date();h.setHours(0,0,0,0);const n=Math.floor((h-new Date(d).setHours(0,0,0,0))/864e5+.5),hr=d.toLocaleTimeString('pt-BR',{hour:'2-digit',minute:'2-digit'});return n<=0?`Hoje às ${hr}`:n===1?`Ontem às ${hr}`:n<7?`${['Domingo','Segunda','Terça','Quarta','Quinta','Sexta','Sábado'][d.getDay()]} às ${hr}`:d.toLocaleDateString('pt-BR',{day:'numeric',month:'short',year:d.getFullYear()===h.getFullYear()?undefined:'numeric'})}
const foto=(u,t,c='')=>u?`<img class="cp ${c}" src="${esc(u)}" alt="" loading="lazy" decoding="async" data-t="${esc(t)}">`:`<span class="cp sem ${c}"><b>${esc(t)}</b></span>`;
document.addEventListener('error',e=>{const i=e.target;if(i.tagName!=='IMG')return;if(i.classList.contains('cp')){const s=document.createElement('span');s.className=i.className+' sem';s.innerHTML=`<b>${esc(i.dataset.t||'')}</b>`;i.replaceWith(s)}else if(i.dataset.mini){const n=+(i.dataset.n||0)+1;i.dataset.n=n;i.style.visibility='hidden';if(n<4)setTimeout(()=>{if(i.isConnected)i.src=i.src.split('?')[0]+'?'+n},n*6000)}else i.style.visibility='hidden'},true);
document.addEventListener('load',e=>{if(e.target.tagName==='IMG'&&e.target.style.visibility)e.target.style.visibility=''},true);
const mini=c=>`<span class="mi"><img data-mini src="pc/mini/${c.id}" alt="" loading="lazy" decoding="async">${c.seg?`<i>${relog(c.seg)}</i>`:''}</span>`;
const arteC=new Map();async function arte(i){if(!i||arteC.has(i.id))return;arteC.set(i.id,'');const g=await pede('GET','g/arte/'+i.id).catch(()=>null)||await pede('GET','pc/arte/'+i.id).catch(()=>null);if(!g){arteC.delete(i.id);return}if(!g.u)return;const m=new Image();m.onload=()=>{if(m.naturalWidth<600)return;arteC.set(i.id,g.u);const e=$(`[data-arte="${i.id}"]`);if(e){e.classList.remove('sc');e.innerHTML=`<img src="${esc(g.u)}" alt="">`}};m.src=g.u}
const figA=i=>{const u=arteC.get(i.id);arte(i);return`<div class="fig ${u?'':'sc'}" data-arte="${i.id}" aria-hidden="true">${u||i.cover?`<img src="${esc(u||i.cover)}" alt="">`:''}</div>`};
const tam=t=>{const n=t.length,p=Math.max(...t.split(/\s+/).map(x=>x.length));return Math.min(n<=14?1:n<=22?.8:n<=36?.64:.52,p>9?10/p:1).toFixed(2)};

/* ---------- pecas ---------- */
const topo=(t,b='')=>`<header class="tp"><h1>${t}</h1>${b||`<button class="rd" data-a="ir" data-v="busca" aria-label="Buscar">${sv(I.busca)}</button>`}</header>${semPc()}`;
const semPc=()=>fora?`<button class="sem-pc" data-a="de-novo">${sv(I.pc,20)}<span><b>Não achei o seu PC</b>Mostrando o que ficou guardado. Toque para tentar de novo.</span></button>`:'';
/* o app do celular nao se atualiza junto com o do PC */
const antes=(a,b)=>{const n=x=>/^\d+\.\d+\.\d+$/.test(x||'')?x.split('.').reduce((t,y)=>t*1000+ +y,0):0;return n(a)>0&&n(a)<n(b)};
const velho=()=>antes(P.versao(),D.inicio?.versao)?`<button class="sem-pc" data-a="atualiza">${sv(I.baixa,20)}<span><b>Atualize o app do celular</b>Ele está na ${P.versao()}, e o PC já está na ${esc(D.inicio.versao)}. Toque para atualizar.</span></button>`:'';
const pil=(l,at,a)=>`<div class="pils" role="group">${l.map(([k,t])=>`<button data-a="${a}" data-v="${esc(k)}" aria-pressed="${k===at}">${esc(t)}</button>`).join('')}</div>`;
const carrega='<div class="esp" role="status">Carregando…</div>',vazio=(t,p,b='')=>`<div class="vz"><h2>${t}</h2><p>${p}</p>${b}</div>`;
const link=i=>/^https:\/\//.test(i.link||'')?i.link:'';
const ja=i=>{const p=prox(i);return!p?'':i.kind==='filme'?'Já vi':`Já ${le(i)?'li':'vi'} o ${n1(p.n)}`};
const pq=i=>{const f=faltam(i);return`<button class="ob" data-a="ir" data-v="obra" data-id="${i.id}">${foto(i.cover,nomeO(i))}<b>${esc(nomeO(i))}</b><span class="${f&&i.status==='andamento'?'nv':''}">${f&&i.status==='andamento'?pl(f,'novo','novos'):i.status==='completo'?i.score?`Nota ${n1(i.score)}`:'Terminado':i.status==='quero'?'Para ver':curto(i)}</span></button>`};
const cli=c=>`<button class="cl" data-a="ir" data-v="clipe" data-id="${c.id}">${mini(c)}<b>${esc(nomeC(c))}</b><span>${esc(c.jogo)}</span></button>`;
const nomeC=c=>(c.nome||'Clipe').replace(/ aos \d+:\d+$/,'').replace(/ \d{4}\.\d{2}\.\d{2} - [\d.]+DVR$/,'');
const clipes=()=>(D.clipes?.clipes||[]).filter(c=>c.tipo!=='talvez');

/* ---------- as telas ---------- */
const est={jogo:'',tipo:'anime',mus:'semana',lol:'partidas',nota:'obra',mostra:24,q:''};
const T={
inicio(){
  const d=D.inicio;if(!d)return topo('Início')+(d===null||fora?vazio('Seu PC não respondeu','Veja se ele está ligado, com o Tsuzuku aberto.','<button class="bt p" data-a="de-novo">Tentar de novo</button>'):carrega);
  const l=vendo(),i=l[0],c=clipes()[0],nv=obras().filter(x=>x.next_at&&x.next_at<Date.now()/1000+7*86400&&x.status!=='completo').sort((a,b)=>a.next_at-b.next_at).slice(0,4);
  return`<div class="ini"><header class="cab"><img src="icone.png" alt="Tsuzuku"><span class="lig ${fora?'':'on'}">${fora?'PC desligado':'PC ligado'}</span><button class="rd" data-a="ir" data-v="busca" aria-label="Buscar">${sv(I.busca)}</button><button class="rd" data-a="ir" data-v="mais" aria-label="Ajustes">${sv(I.conf)}</button></header>
  ${i?`<section class="cx her" style="--f:${tam(nomeO(i))}">${figA(i)}${i.cover?`<img class="hc" src="${esc(i.cover)}" alt="">`:''}<div class="ht"><button class="ti" data-a="ir" data-v="obra" data-id="${i.id}"><h1><span>${esc(nomeO(i))}</span></h1></button><p>${proxT(i)}</p></div><div class="ac">${link(i)||le(i)&&i.pc?`<button class="bt p" data-a="${le(i)&&i.pc!==0?'continua':'abre'}" data-id="${i.id}">${sv(PLAY,15,1)}Continuar</button>`:`<button class="bt p" data-a="ir" data-v="obra" data-id="${i.id}">Ver a ficha</button>`}${prox(i)?`<button class="bt" data-a="passo" data-id="${i.id}" data-d="1">${ja(i)}</button>`:''}</div></section>`:`<section class="cx vz"><h2>Nada em andamento</h2><p>O que você estiver vendo ou lendo aparece aqui.</p></section>`}
  ${semPc()}${velho()}${l.length>1?`<section class="cx fil"><h2>Continue de onde parou</h2><div class="lado">${l.slice(1,13).map(pq).join('')}</div></section>`:''}
  ${c?`<section class="cx uc"><button class="lin" data-a="ir" data-v="clipe" data-id="${c.id}">${mini(c)}<span><small>Clipe mais novo</small><b>${esc(nomeC(c))}</b><small>${esc(c.jogo)}, ${quando(c.ts).toLowerCase()}</small></span></button></section>`:''}
  ${nv.length?`<section class="cx ag"><h2>Sai nos próximos dias</h2>${nv.map(x=>`<button class="lin" data-a="ir" data-v="obra" data-id="${x.id}">${foto(x.cover,nomeO(x),'pp')}<span><b>${esc(nomeO(x))}</b><small>${quando2(x.next_at)}</small></span></button>`).join('')}</section>`:''}</div>`;
},
clipes(){
  const l=clipes();if(!D.clipes)return topo('Clipes')+(D.clipes===null||fora?vazio('Sem clipes por aqui','Eles aparecem quando o PC responder.'):carrega);
  const g={};l.forEach(c=>g[c.jogo]=(g[c.jogo]||0)+1);const js=Object.entries(g).sort((a,b)=>b[1]-a[1]).slice(0,12).map(x=>x[0]),f=est.jogo==='*'?l.filter(c=>c.fav):est.jogo?l.filter(c=>c.jogo===est.jogo):l,[p,...r]=f;
  return topo('Clipes')+pil([['','Todos'],['*','Com estrela'],...js.map(j=>[j,j])],est.jogo,'fjogo')+(p?`<button class="gr" data-a="ir" data-v="clipe" data-id="${p.id}">${mini(p)}<span class="tx"><i class="pb">${sv(PLAY,17,1)}</i><span><b>${esc(nomeC(p))}</b><small>${esc(p.jogo)}, ${quando(p.ts).toLowerCase()}</small></span></span></button><div class="g2">${r.slice(0,est.mostra).map(cli).join('')}</div>${r.length>est.mostra?'<button class="bt cheio" data-a="mais-c">Mostrar mais</button>':''}`:vazio(est.jogo==='*'?'Nenhum clipe com estrela':'Nenhum clipe ainda',est.jogo==='*'?'Abra um clipe e toque em Estrela para guardar aqui.':'Os clipes do Tsuzuku, do NVIDIA App e do Discord aparecem aqui.'));
},
clipe(id){
  const c=(D.clipes?.clipes||[]).find(x=>x.id===id)||morte(id);if(!c)return volta('Clipe')+(D.clipes?vazio('Esse clipe saiu do PC','Ele foi apagado ou mudou de pasta.'):carrega);
  const m=c.partida?clipes().filter(x=>x.partida===c.partida&&x.id!==id):[],o=m.length?m:clipes().filter(x=>x.jogo===c.jogo&&x.id!==id).slice(0,6);
  return`${volta(esc(c.jogo||'League of Legends'))}<div class="pv" id="pv"><video id="vid" playsinline preload="metadata" poster="pc/mini/${c.id}"></video><div class="pp0" id="pp0"></div><button class="pbt" data-a="toca" aria-label="Tocar">${sv(PLAY,24,1)}</button><button class="pch" data-a="cheia" aria-label="Tela cheia">${sv(I.cheia,20)}</button></div>
  <div class="tl"><input type="range" id="tl" min="0" max="1000" value="0" aria-label="Momento do vídeo"><div><span id="t0">0:00</span><span id="t1">${c.seg?relog(c.seg):''}</span></div></div>
  <div class="cb"><h1 class="md">${esc(nomeC(c))}</h1><p class="mu">${quando(c.ts)}${c.jt!=null?`, aos ${relog(c.jt)} da partida`:''}, ${mb(c.tam)}</p></div>
  <div class="g3"><button class="qd p" data-a="enviar" data-id="${id}">${sv(I.envia)}Enviar</button><button class="qd" data-a="salvar" data-id="${id}">${sv(I.baixa)}Baixar</button>${c.morte?`<button class="qd" data-a="ir" data-v="partida" data-id="${esc(c.partida||'')}" ${c.partida?'':'disabled'}>${sv(I.vai)}Partida</button>`:`<button class="qd ${c.fav?'on':''}" data-a="estrela" data-id="${id}" aria-pressed="${!!c.fav}">${sv(I.star,22,c.fav?1:0)}Estrela</button>`}</div>
  <div class="cx ql"><span><b>Qualidade</b><small id="qtx"></small></span><select id="qs" aria-label="Qualidade"><option value="auto">Automática</option><option value="menor">Menor</option><option value="leve">Bem leve</option><option value="original">Original</option></select></div>
  ${c.partida&&!c.morte&&D.lol?.partidas?.some(p=>p.id===c.partida)?`<button class="cx lin sg" data-a="ir" data-v="partida" data-id="${esc(c.partida)}"><span><b>Ver a partida</b><small>Placar, erros e os outros vídeos dela</small></span>${sv(I.vai,20)}</button>`:''}
  ${o.length?`<h2>${m.length?'Da mesma partida':'Mais deste jogo'}</h2><div class="g2">${o.map(cli).join('')}</div>`:''}`;
},
estante(){
  if(!D.inicio)return topo('Estante')+carrega;const k=est.tipo,l=obras().filter(i=>k==='manga'?le(i)&&i.kind!=='novel':i.kind===k);
  const S=[['andamento','Em andamento'],['quero',k==='manga'?'Para ler':'Para ver'],['pausado','Pausados'],['completo','Terminados'],['largado','Largados']],ou=l.filter(i=>!S.some(s=>s[0]===i.status));
  return topo('Estante')+pil([['anime','Animes'],['serie','Séries'],['filme','Filmes'],['manga','Mangás'],['novel','Novels']],k,'ftipo')+(l.length?[...S,['','Outros']].map(([s,t])=>{const x=s?l.filter(i=>i.status===s):ou;return x.length?`<section class="cx es"><h2>${t} <small>${x.length}</small></h2><div class="g3c">${x.slice(0,s==='andamento'||est['s'+s]?500:9).map(pq).join('')}</div>${x.length>9&&s!=='andamento'&&!est['s'+s]?`<button class="bt cheio" data-a="abre-s" data-v="${s}">Ver os ${x.length}</button>`:''}</section>`:''}).join(''):vazio('Nada aqui ainda','Adicione a primeira obra.'))+'<button class="bt cheio" data-a="ir" data-v="adicionar">Adicionar obra</button>';
},
obra(id){
  const i=(D.inicio?.itens||[]).find(x=>x.id==id);if(!i)return volta('Obra')+(D.inicio?vazio('Essa obra saiu da estante',''):carrega);
  const p=prox(i),ns=D['obra/'+id]?.notas||[],f=faltam(i),ep=i.kind!=='filme'&&(i.progress||0)>0,ne=est.nota==='ep'&&ep,at=ne?ns.find(n=>n.temp===(i.kind==='serie'?i.season||1:1)&&n.num===i.progress)?.nota:i.score,un=le(i)?'capítulo':'episódio';
  const melhor=ns.filter(n=>n.nota).sort((a,b)=>b.nota-a.nota)[0],q={anime:'Anime',serie:'Série',filme:'Filme',manga:'Mangá',manhua:'Manhua',manhwa:'Manhwa',novel:'Novel'}[i.kind];
  return`<div class="fi">${figA(i)}<button class="rd vt" data-a="volta" aria-label="Voltar">${sv(I.volta)}</button><div class="ft" style="--f:${tam(nomeO(i))}"><h1>${esc(nomeO(i))}</h1><p class="mu">${q}${i.autor?`, de ${esc(i.autor)}`:''}${i.kind==='novel'&&i.season>1?`, volume ${i.season}`:''}${i.total>0&&i.kind!=='filme'?`, ${pl(i.total,un,un+'s')}`:''}${i.next_at?`. Próximo: ${quando2(i.next_at).toLowerCase()}`:''}</p></div></div>
  ${i.kind==='filme'?`<button class="bt cheio ${i.progress>=1?'':'p'}" data-a="passo" data-id="${i.id}" data-d="${i.progress>=1?-1:1}">${i.progress>=1?'Desmarcar':'Já vi'}</button>`:`<div class="cx cn"><button class="rd g" data-a="passo" data-id="${i.id}" data-d="-1" aria-label="Voltar um">${sv(I.menos,26)}</button><div><b class="nu">${i.kind==='serie'?`T${i.season||1} E${n1(i.progress||0)}`:`${n1(i.progress||0)}${i.total>0?` de ${n1(i.total)}`:''}`}</b><small>${f?`<b class="nv">${pl(f,'novo','novos')}</b>`:le(i)?'capítulos lidos':'episódios vistos'}</small></div><button class="rd g p" data-a="passo" data-id="${i.id}" data-d="1" aria-label="Marcar mais um" ${p?'':'disabled'}>${sv(I.mais,26)}</button></div>`}
  ${le(i)&&i.pc!==0?noPc(i):link(i)?`<button class="bt p cheio" data-a="abre" data-id="${i.id}">${sv(PLAY,15,1)}${p&&i.kind!=='filme'?`Continuar no ${un} ${n1(p.n)}`:'Abrir'}</button>`:''}
  <section><div class="tn"><h2>Sua nota</h2>${ep?pil([['obra','Da obra'],['ep',`${le(i)?'Cap.':'Ep.'} ${n1(i.progress)}`]],ne?'ep':'obra','fnota'):''}</div><div class="nts">${[...Array(10)].map((_,n)=>`<button data-a="nota" data-id="${i.id}" data-n="${n+1}" aria-pressed="${Math.round(at||0)===n+1}">${n+1}</button>`).join('')}</div></section>
  ${ns.length?`<section class="cx"><h2>${le(i)?'Notas dos capítulos':'Notas dos episódios'}</h2><p class="mu">O melhor foi o ${i.kind==='serie'?`T${melhor.temp} E`:''}${n1(melhor.num)}, com ${n1(melhor.nota)}.</p><div class="nes">${ns.map(n=>`<span><small>${i.kind==='serie'?`T${n.temp} E`:''}${n1(n.num)}</small><b>${n1(n.nota)}</b></span>`).join('')}</div></section>`:''}`;
},
jogos(){
  const d=D.jogos;if(!d)return topo('Jogos')+(d===null||fora?vazio('Sem os jogos por aqui','Eles aparecem quando o PC responder.'):carrega);
  const s=d.dias.reduce((a,x)=>a+x.seg,0),mx=Math.max(3600,...d.dias.map(x=>x.seg));
  return topo('Jogos')+`<section class="cx gf"><div class="tn"><b>Últimos 7 dias</b><b class="nu">${tempo(s)}</b></div><div class="bs">${d.dias.map((x,n)=>`<span class="${n===6?'on':''}" title="${tempo(x.seg)}"><i style="height:${Math.max(3,Math.round(x.seg/mx*92))}px"></i>${'DSTQQSS'[x.sem]}</span>`).join('')}</div></section>${d.jogos.map(j=>{const n=clipes().filter(c=>c.jogo===j.title).length;return`<button class="cx jg" data-a="ir" data-v="${lolJ(j)&&D.inicio?.lol?'lol':'jogo'}" data-id="${j.id}">${foto(j.cover,j.title,'jc')}<span><b>${esc(j.title)}</b><small>${[n?pl(n,'clipe','clipes'):'',j.ultima?(n?quando(j.ultima).toLowerCase():quando(j.ultima)):n?'ainda não abriu':'Ainda não abriu'].filter(Boolean).join(', ')}</small></span><span class="dr"><b class="nu">${tempo(j.semana||j.total)}</b><small>${j.semana?'semana':'total'}</small></span></button>`}).join('')||vazio('Nenhum jogo ainda','Adicione jogos no Tsuzuku do PC.')}`;
},
jogo(id){
  const j=D.jogos?.jogos.find(x=>x.id==id),d=D['jogo/'+id];if(!j)return volta('Jogo')+carrega;const l=clipes().filter(c=>c.jogo===j.title);
  return`<div class="fi jf"><div class="fig sc" aria-hidden="true">${j.cover?`<img src="${esc(j.cover)}" alt="">`:''}</div><button class="rd vt" data-a="volta" aria-label="Voltar">${sv(I.volta)}</button><div class="ft" style="--f:${tam(j.title)}"><h1>${esc(j.title)}</h1></div></div>
  <div class="ns"><div><b class="nu">${tempo(j.total)}</b><small>no total</small></div><div><b class="nu">${tempo(j.semana)}</b><small>em 7 dias</small></div><div><b class="nu">${n1(l.length)}</b><small>${l.length===1?'clipe':'clipes'}</small></div></div>
  ${l.length?`<h2>Clipes</h2><div class="g2">${l.slice(0,est.mostra).map(cli).join('')}</div>${l.length>est.mostra?'<button class="bt cheio" data-a="mais-c">Mostrar mais</button>':''}`:''}
  ${d?.sessoes?.length?`<section class="cx"><h2>Últimas vezes</h2>${d.sessoes.slice(0,8).map(s=>`<div class="ln"><span>${quando(s.ts)}</span><b>${tempo(s.seconds)}</b></div>`).join('')}</section>`:''}
  ${d?.musicas?.length?`<section class="cx"><h2>Tocou jogando</h2>${d.musicas.map(m=>`<div class="ln"><span><b>${esc(m.title)}</b><small>${esc(m.artist)}</small></span><small>${pl(m.plays,'vez','vezes')}</small></div>`).join('')}</section>`:''}`;
},
lol(){
  const d=D.lol,ps=d?.partidas||[],l=clipes().filter(c=>c.partida||/^league of legends$/i.test(c.jogo)),ms=(D.clipes?.mortes||[]).map(x=>morte(x.id)),u=ps.slice(0,20),w=u.filter(p=>p.win).length,k=u.reduce((a,p)=>[a[0]+p.k+p.a,a[1]+p.d],[0,0]),sem=Date.now()/1000-7*86400;
  return`${volta('League of Legends')}${d===undefined?carrega:!ps.length&&!l.length?vazio('Sem partidas ainda','Coloque a sua chave da Riot na aba LoL do PC.'):`<div class="ns"><div><b class="nu">${w}</b><small>vitórias em ${u.length}</small></div><div><b class="nu">${n1(k[0]/Math.max(1,k[1]))}</b><small>de KDA</small></div><div><b class="nu">${l.filter(c=>c.ts>sem).length}</b><small>clipes na semana</small></div></div>
  ${pil([['partidas','Partidas'],['clipes','Clipes'],['mortes','Mortes']],est.lol,'flol')}${est.lol==='partidas'?ps.slice(0,est.mostra).map(p=>{const n=l.filter(c=>c.partida===p.id).length;return`<button class="cx pt ${p.win?'w':''}" data-a="ir" data-v="partida" data-id="${esc(p.id)}">${champ(p.champ,46)}<span><b>${nmC(p.champ)} <i>${p.win?'Vitória':'Derrota'}</i></b><small>${FILA[p.fila]||'Partida'}, ${quando(p.ts/(p.ts>1e11?1000:1)).toLowerCase()}</small></span><span class="dr"><b>${p.k}/${p.d}/${p.a}</b><small class="${n?'nv':''}">${n?pl(n,'clipe','clipes'):'sem clipe'}</small></span></button>`}).join('')+(ps.length>est.mostra?'<button class="bt cheio" data-a="mais-c">Mostrar mais</button>':''):est.lol==='clipes'?`<div class="g2">${l.slice(0,est.mostra).map(cli).join('')}</div>${l.length>est.mostra?'<button class="bt cheio" data-a="mais-c">Mostrar mais</button>':''}`||'':ms.length?`<div class="g2">${ms.slice(0,est.mostra).map(cli).join('')}</div>`:vazio('Nenhuma morte gravada','O PC guarda as das últimas partidas, quando a gravação está ligada.')}`}`;
},
partida(id){
  const b=D.lol?.partidas?.find(p=>p.id===id),d=D['partida/'+id],r=d?.r||b;if(!r)return volta('Partida')+(d===null?vazio('Não achei essa partida',''):carrega);
  const cs=clipes().filter(c=>c.partida===id),ms=(D.clipes?.mortes||[]).filter(m=>m.partida===id).map(x=>morte(x.id)),F={'0':v=>n1(Math.round(v)),'1':n1,'%':v=>Math.round(v*(v<=1?100:1))+'%',t:v=>v?relog(v):'—'},R=d?.resumo||{};
  return`${volta('Partida')}<div class="cx pc ${r.win?'w':''}">${champ(r.champ,72)}<div><h1 class="md">${r.win?'Vitória':'Derrota'}</h1><p class="mu">${nmC(r.champ)}${r.opp?` contra ${nmC(r.opp)}`:''}, ${Math.round(r.dur/60)} min</p><b class="nu">${r.k}/${r.d}/${r.a}</b></div></div>
  ${cs.length?`<h2>Clipes</h2><div class="g2">${cs.map(cli).join('')}</div>`:''}${ms.length?`<h2>Suas mortes</h2><div class="g2">${ms.map(cli).join('')}</div>`:''}
  ${R.faults?.length?`<section class="cx"><h2>O que pesou</h2>${R.faults.map(f=>`<div class="pf"><b>${esc(f.title)}</b><p>${esc(f.why||f.tip)}</p></div>`).join('')}</section>`:''}${R.good?.length?`<section class="cx"><h2>O que foi bem</h2><ul>${R.good.map(g=>`<li>${esc(g)}</li>`).join('')}</ul></section>`:''}
  ${d?.linhas?.length?`<section class="cx"><h2>Você e ${nmC(r.opp)||'o oponente'}</h2><table><tr><th></th><th>Você</th><th>${nmC(r.opp)||'Ele'}</th></tr>${d.linhas.map(l=>`<tr><td>${esc(l.label)}</td><td class="${(l.lower?l.me<l.opp:l.me>l.opp)?'bo':''}">${(F[l.fmt]||n1)(l.me)}</td><td>${(F[l.fmt]||n1)(l.opp)}</td></tr>`).join('')}</table></section>`:''}`;
},
musicas(){
  const d=D['musicas?p='+est.mus],[a,...l]=d?.tracks||[];
  return topo('Músicas')+pil([['semana','Semana'],['mes','Mês'],['ano','Ano']],est.mus,'fmus')+(!d?d===null||fora?vazio('Sem as músicas por aqui',''):carrega:a?`<section class="mt">${foto(a.cover,a.title,'dc')}<div><small>A mais ouvida</small><h1 class="md">${esc(a.title)}</h1><p>${esc(a.artist)}, ${pl(a.plays,'vez','vezes')}</p></div></section><ol class="cx ml">${l.slice(0,29).map((m,n)=>`<li><i>${n+2}</i>${foto(m.cover,'','mc')}<span><b>${esc(m.title)}</b><small>${esc(m.artist)}</small></span><small>${pl(m.plays,'vez','vezes')}</small></li>`).join('')}</ol>`:vazio('Nada tocou nesse período','O PC conta o que você ouve no Spotify e em outros programas.'));
},
busca(){return`${volta('Buscar')}<input id="bq" type="search" placeholder="Obra, jogo ou clipe" aria-label="Buscar" value="${esc(est.q)}" autocomplete="off"><div id="br">${achados()}</div>`},
adicionar(){return`${volta('Adicionar obra')}${pil([['anime','Anime'],['serie','Série'],['filme','Filme'],['ler','Mangá'],['novel','Novel']],est.ak||'anime','fadd')}<form id="fa"><input id="aq" type="search" placeholder="Nome da obra" aria-label="Nome da obra" value="${esc(est.aq||'')}" autocomplete="off" required><button class="bt p">Procurar</button></form><div id="ar">${resAdd()}</div>`},
mais(){return`${volta('Ajustes')}<section class="cx"><div class="ln"><span>PC</span><b>${esc(pcNome||D.inicio?.nome||'')}</b></div><div class="ln"><span>Conexão</span><b id="cam">…</b></div><div class="ln"><span>Tsuzuku do PC</span><b>${esc(D.inicio?.versao||'')}</b></div><div class="ln"><span>Tsuzuku do celular</span><b>${esc(P.versao())}</b></div></section><button class="bt cheio" data-a="atualiza">Procurar atualização</button><p class="mu">O visual é o mesmo do PC. Para mudar, abra Ajustes, Aparência, no computador.</p><button class="bt cheio" data-a="sair">Sair deste celular</button><p class="mu">Sair apaga daqui tudo o que ficou guardado do seu PC. Para voltar, você lê o código de novo.</p>`},
entrar(){return entrar()}
};
const volta=t=>`<header class="vb"><button class="rd" data-a="volta" aria-label="Voltar">${sv(I.volta)}</button><b>${t}</b></header>${semPc()}`;
const lolJ=j=>/^league of legends$/i.test(j.title),FILA={400:'Normal',420:'Solo/duo',430:'Normal',440:'Flex',450:'ARAM',480:'Rápida',490:'Rápida',700:'Clash'},nmC=k=>esc(D.lol?.nomes?.[k]?.[0]||k||''),champ=(k,s)=>{const a=D.lol?.nomes?.[k]?.[1];return a?`<img class="ch" style="width:${s}px;height:${s}px" src="pc/lolimg/champion/${esc(a)}.png" alt="" loading="lazy">`:`<span class="ch" style="width:${s}px;height:${s}px"></span>`};
const mb=b=>b>1e9?n1(b/1e9)+' GB':n1(Math.max(.1,b/1e6))+' MB';
function morte(id){const m=(D.clipes?.mortes||[]).find(x=>x.id===id);return m&&{id,nome:`Morte${m.champ?` de ${m.champ}`:''} aos ${relog(m.t||0)}`,jogo:'League of Legends',ts:(m.ini||0)+(m.t||0),jt:m.t,tam:m.tam,partida:m.partida,morte:true}}
function quando2(t){const d=new Date(t*1000),h=new Date();h.setHours(0,0,0,0);const n=Math.floor((new Date(d).setHours(0,0,0,0)-h)/864e5+.5),hr=d.toLocaleTimeString('pt-BR',{hour:'2-digit',minute:'2-digit'});return n<=0?`Hoje às ${hr}`:n===1?`Amanhã às ${hr}`:`${['Domingo','Segunda','Terça','Quarta','Quinta','Sexta','Sábado'][d.getDay()]} às ${hr}`}
const limpo=s=>String(s||'').normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
function achados(){
  const q=limpo(est.q).trim().split(/\s+/).filter(Boolean);if(!q.length)return'';const t=s=>q.every(x=>limpo(s).includes(x));
  const o=obras().filter(i=>t(i.title+' '+(i.nome_pt||''))).slice(0,12),j=(D.jogos?.jogos||(D.inicio?.itens||[]).filter(i=>i.kind==='jogo')).filter(x=>t(x.title)).slice(0,6),c=clipes().filter(x=>t(x.nome+' '+x.jogo)).slice(0,12);
  return(o.length?`<h2>Obras</h2><div class="g3c">${o.map(pq).join('')}</div>`:'')+(j.length?`<h2>Jogos</h2>${j.map(x=>`<button class="cx lin sg" data-a="ir" data-v="${lolJ(x)&&D.inicio?.lol?'lol':'jogo'}" data-id="${x.id}"><span><b>${esc(x.title)}</b></span>${sv(I.vai,20)}</button>`).join('')}`:'')+(c.length?`<h2>Clipes</h2><div class="g2">${c.map(cli).join('')}</div>`:'')||vazio('Nada com esse nome','Procurei nas suas obras, nos jogos e nos clipes.');
}
const resAdd=()=>est.ares===0?carrega:!est.ares?'':est.ares.length?est.ares.map((x,n)=>{const ja=obras().find(i=>i.source===x.source&&String(D.inicio.itens.find(y=>y.id===i.id)?.source_id)===String(x.source_id)||i.title===x.title);return`<div class="cx lin sg">${foto(x.cover,x.title,'pp')}<span><b>${esc(x.nome_pt||x.title)}</b><small>${esc([x.year,x.total?pl(x.total,LER.includes(x.kind)?'capítulo':'episódio',LER.includes(x.kind)?'capítulos':'episódios'):'',x.kind==='novel'&&'Novel',x.autor].filter(Boolean).join(', '))}</small></span>${ja?'<small>Na estante</small>':`<button class="bt" data-a="poe" data-n="${n}">Adicionar</button>`}</div>`}).join(''):vazio('Não achei','Confira o nome ou tente em inglês.');

/* ---------- entrar ---------- */
let ent={passo:'ler'};
function entrar(){
  const e=ent.erro?`<p class="er" role="alert">${esc(ent.erro)}</p>`:'';
  if(ent.passo==='senha')return`<div class="en"><img class="li" src="icone.png" alt="Tsuzuku"><h1>Entre no seu PC</h1><p class="mu">Use o usuário e a senha que você criou no Tsuzuku do computador${ent.nome?` (${esc(ent.nome)})`:''}.</p>${e}<form id="fe"><label>Usuário<input name="u" required autocapitalize="none" autocorrect="off" spellcheck="false" autocomplete="username" value="${esc(ent.u||'')}"></label><label>Senha<input name="s" type="password" required autocomplete="current-password"></label><button class="bt p cheio" ${ent.indo?'disabled':''}>${ent.indo?'Entrando…':'Entrar'}</button></form><p class="mu ca">${sv(I.cad,20)}<span>A conexão é criptografada. Seus arquivos continuam só no seu PC.</span></p><button class="lk" data-a="ler-dnv">Ler outro código</button></div>`;
  if(ent.passo==='espera')return`<div class="en ce"><span class="bo0">${sv(I.pc,56)}</span><h1>Confirme no PC</h1><p>Apareceu um aviso no seu computador. Confira se o número é o mesmo e clique em Permitir.</p><b class="nn">${esc(ent.numero)}</b><button class="bt" data-a="cancela">Cancelar</button></div>`;
  return`<div class="en"><img class="li" src="icone.png" alt="Tsuzuku"><h1>Seu Tsuzuku no celular</h1><p class="mu">Seus clipes, jogos, estante e músicas, direto do seu PC.</p>${e}<ol><li>No Tsuzuku do computador, abra <b>Ajustes, Celular</b>.</li><li>Crie o usuário e a senha, se ainda não criou.</li><li>Leia aqui o código que aparece na tela.</li></ol><button class="bt p cheio" data-a="escanear" ${ent.indo?'disabled':''}>${sv(I.qr,20)}${ent.indo?'Procurando o seu PC…':'Ler o código'}</button></div>`;
}
/* o leitor de QR (ou a camera do celular) devolve o endereco aqui */
window.foiLido=async t=>{if(!t)return;if(pilha.at(-1)?.t!=='entrar'){if(t.startsWith('tsuzuku://'))aviso('Este celular já entrou no PC. Para trocar de PC, saia primeiro em Ajustes.');return}ent={passo:'ler',indo:true};pinta('*');try{const r=await pede('POST','l/parear',{link:t});ent={passo:'senha',nome:r.nome}}catch(e){ent={passo:'ler',erro:e.fora?'Não consegui falar com o seu PC. Veja se ele está com internet e o código ainda na tela.':e.message}}pinta('*');$('#fe input')?.focus()};
window.erroLer=t=>{ent={passo:'ler',erro:t};pinta('*')};
async function espera(){const eu=ent;while(ent===eu&&ent.passo==='espera'){let r;try{r=await pede('GET','l/espera')}catch(e){if(!e.fora){ent={passo:'ler',erro:e.message};return pinta('*')}await dorme(1500);continue}if(ent!==eu)return;if(r.r===true){pilha.length=0;return vai('inicio',null,1)}if(r.r===false){ent={passo:'ler',erro:'O PC não permitiu, ou ninguém respondeu em 2 minutos. Leia o código de novo.'};return pinta('*')}await dorme(1200)}}
const dorme=t=>new Promise(r=>setTimeout(r,t));

/* ---------- o video ---------- */
let vq=null;const leves=new Map();
/* por onde o celular esta falando com o PC: casa, direto ou ponte (o servidor de passagem, que e bem lento) */
const caminho=()=>pede('GET','l/estado').then(r=>r.caminho,()=>null);
/* a ligacao comeca pela ponte e vira direta em alguns segundos: espera antes de desistir */
const naPonte=async()=>{for(let i=0;i<6;i++){if(await caminho()!=='ponte')return false;await dorme(600)}return true};
function soltaLeves(){for(const u of leves.values())URL.revokeObjectURL(u);leves.clear()}
function monta(){
  const v=$('#vid');if(!v)return;const id=pilha.at(-1).id,t=$('#tl');let quer=est.qual||'auto',ja='';
  const poe=(q,tx,u)=>{if($('#vid')!==v)return;ja=q;const p=v.currentTime,toca=!v.paused;v.src=u||`pc/video/${id}${q==='menor'?'?q=menor':''}`;if(p)v.currentTime=p;if(toca)v.play().catch(()=>{});$('#pp0').textContent='';$('#qtx').textContent=tx};
  const leve=async(eu,auto)=>{const vivo=()=>vq===eu&&$('#vid')===v;
    $('#qtx').textContent=auto?'Bem leve, porque esta internet não liga direto ao PC':'Bem leve, para internet ruim';
    if(!leves.has(id)){for(;;){let r;try{r=await pede('GET',`pc/prepara/${id}?q=leve`)}catch{r={sem:true}}if(!vivo())return;if(r.pronto)break;if(r.sem)return poe('original','Original. Pode travar nesta internet');$('#pp0').textContent=`Preparando o vídeo… ${r.pct}%`;await dorme(700)}
      // nesta rede o video so toca liso se vier inteiro antes
      try{const r=await fetch(`pc/video/${id}?q=leve`),n=+r.headers.get('content-length')||1,l=r.body.getReader(),b=[];if(!r.ok)throw 0;let k=0,olhou=Date.now();for(;;){const{done,value}=await l.read();if(!vivo()){l.cancel();return}if(auto&&Date.now()-olhou>4000){olhou=Date.now();if(await caminho()==='direto'){l.cancel();return decide('auto')}}if(done)break;b.push(value);k+=value.length;$('#pp0').textContent=`Carregando ${Math.min(99,Math.round(k*100/n))}%`}if(k<n)throw 0;if(leves.size>7){const[a,u]=leves.entries().next().value;URL.revokeObjectURL(u);leves.delete(a)}leves.set(id,URL.createObjectURL(new Blob(b,{type:'video/mp4'})))}catch{if(vivo())$('#pp0').textContent='A internet caiu no meio. Toque em Qualidade para tentar de novo.';return}}
    poe('leve',auto?'Bem leve, porque esta internet não liga direto ao PC':'Bem leve, para internet ruim',leves.get(id))};
  const decide=async(q,erro)=>{const eu=vq={};if(q==='leve'||q==='auto'&&await naPonte()){if(vq===eu)leve(eu,q==='auto');return}if(vq!==eu)return;if(q==='original'||q==='auto'&&!P.medida())return poe('original',q==='auto'?'Original, porque você está no Wi-Fi':'Como foi gravado');
    $('#qtx').textContent='Fazendo a versão menor…';for(;;){let r;try{r=await pede('GET','pc/prepara/'+id)}catch{r={sem:true}}if(vq!==eu||$('#vid')!==v)return;if(r.pronto)return poe('menor',erro?'Menor, porque o celular não abre a original':'Menor, para gastar menos dados');if(r.sem)return poe('original','Original. O PC não pôde fazer a menor agora');$('#pp0').textContent=`Preparando o vídeo… ${r.pct}%`;await dorme(700)}};
  v.addEventListener('error',()=>{if(ja==='original'&&v.error?.code>=3)decide('menor',1);else if(ja&&v.error&&v.isConnected)$('#pp0').textContent=fora?'O PC não respondeu.':'Não consegui abrir este vídeo.'});
  const bt=$('.pbt'),pt=()=>{if(!v.isConnected)return;bt.innerHTML=sv(v.paused?PLAY:PAUSA,24,1);bt.setAttribute('aria-label',v.paused?'Tocar':'Pausar');$('#pv').classList.toggle('to',!v.paused)};v.onplay=v.onpause=pt;
  v.onloadedmetadata=()=>{if(v.isConnected)$('#t1').textContent=relog(v.duration)};v.ontimeupdate=()=>{if(!v.isConnected)return;if(!t.matches(':active'))t.value=v.duration?v.currentTime/v.duration*1000:0;t.style.setProperty('--p',t.value/10+'%');$('#t0').textContent=relog(v.currentTime)};
  t.oninput=()=>{if(v.duration){v.currentTime=t.value/1000*v.duration;t.style.setProperty('--p',t.value/10+'%')}};$('#qs').value=quer;$('#qs').onchange=e=>{est.qual=e.target.value;decide(est.qual)};$('#pv').onclick=e=>{if(!e.target.closest('button'))A.toca()};decide(quer);
}
/* traz o clipe para o celular, contando quanto falta */
async function traz(id,b,q){
  const c=(D.clipes?.clipes||[]).find(x=>x.id===id)||morte(id),era=b.innerHTML;b.disabled=true;const diz=t=>{if(b.isConnected)b.lastChild.textContent=t};
  try{if(q&&await naPonte()){q='leve';aviso('Esta internet não liga direto ao PC: o vídeo vai mais leve.')}
    if(q){for(;;){const r=await pede('GET',`pc/prepara/${id}?q=${q}`);if(r.pronto)break;if(r.sem){q='';break}diz(`Diminuindo ${r.pct}%`);await dorme(700)}}
    await pede('POST','l/baixar',{id,nome:`${nomeC(c)}${c.jt!=null?` ${relog(c.jt).replace(':','.')}`:''}`,q});for(;;){await dorme(300);const r=await pede('GET','l/baixar');if(r?.erro)throw Object.assign(new Error(r.erro==='fora'?'O PC não respondeu. Tente de novo.':r.erro));if(r?.arquivo)return r.arquivo;diz(`${r?.pct||0}%`)}}
  finally{if(b.isConnected){b.disabled=false;b.innerHTML=era}}
}

/* ---------- andar ---------- */
const pilha=[],PEDE={inicio:()=>['inicio','clipes'],clipes:()=>['clipes'],clipe:()=>['clipes','lol'],estante:()=>['inicio'],obra:i=>['inicio','obra/'+i,...(obras().some(x=>x.id==i&&le(x))?['caps/'+i]:[])],ler:()=>[],jogos:()=>['jogos','inicio','clipes'],jogo:i=>['jogos','jogo/'+i,'clipes'],lol:()=>['lol','clipes'],partida:i=>['partida/'+i,'lol','clipes'],musicas:()=>['musicas?p='+est.mus],busca:()=>['inicio','clipes','jogos'],adicionar:()=>['inicio'],mais:()=>['inicio'],entrar:()=>[]};
function vai(t,id,novo){if(novo)pilha.length=0;const a=pilha.at(-1);if(a)a.y=scrollY;if(NAV.some(n=>n[0]===t)&&t!=='inicio'){pilha.length=0;pilha.push({t:'inicio'})}else if(t==='inicio')pilha.length=0;pilha.push({t,id});est.mostra=24;desenha();scrollTo(0,0);carregaT()}
function carregaT(f){const p=pilha.at(-1);for(const k of PEDE[p.t](p.id))busca(k,f)}
window.voltar=()=>{if($('#fo').open){$('#fo').close();return}if(document.fullscreenElement){document.exitFullscreen();return}if(pilha.length<2)return P.sair();pilha.pop();desenha();scrollTo(0,pilha.at(-1).y||0);carregaT()};
/* so refaz a tela quando algo dela mudou, e nunca por cima do video ou do que a pessoa escreve */
function pinta(k){const p=pilha.at(-1);if(!p)return;if(k==='inicio')veste();if(k!=='*'&&!PEDE[p.t](p.id).includes(k))return;if(p.t==='ler')return;if(p.t==='clipe'&&$('#vid')&&(D.clipes?.clipes.some(c=>c.id===p.id)||morte(p.id)))return;if(['busca','adicionar'].includes(p.t)&&k!=='*'){const b=$('#br');if(b)b.innerHTML=achados();return}desenha()}
function desenha(){
  fechaLer();const vv=$('#vid');if(vv){vq=null;vv.pause();vv.removeAttribute('src');vv.load()}
  const p=pilha.at(-1),y=scrollY,lados=$$('.lado,.pils').map(e=>e.scrollLeft);$('#tela').innerHTML=T[p.t](p.id);$('#tela').className='t-'+p.t;$$('.lado,.pils').forEach((e,n)=>{if(lados[n])e.scrollLeft=lados[n]});scrollTo(0,y);
  const n=$('#nav'),ab=NAV.some(x=>x[0]===p.t)||['obra','jogo','lol','partida','busca','adicionar','mais'].includes(p.t),at=NAV.some(x=>x[0]===p.t)?p.t:{obra:'estante',adicionar:'estante',jogo:'jogos',lol:'jogos',partida:'jogos'}[p.t]||'inicio';n.hidden=!ab;n.innerHTML=NAV.map(([k,t,d])=>`<button data-a="aba" data-v="${k}" ${k===at?'aria-current="page"':''}>${sv(d,23)}${t}</button>`).join('');
  if(p.t==='clipe')monta();if(p.t==='ler')montaLer(p.id);if(p.t==='mais')pede('GET','l/estado').then(r=>{const e=$('#cam');if(e)e.textContent={casa:'No Wi-Fi de casa',direto:'Direto, pela internet',ponte:'Por um servidor de passagem, mais lento'}[r.caminho]||'Sem conexão'}).catch(()=>{});
}
const VIS=['cinema','vitrine','rpg','ceu','comando','manga','blocos','neon','estante','caderno'];
function veste(){const v=VIS.includes(D.inicio?.visual)?D.inicio.visual:'';document.documentElement.dataset.tema=v;requestAnimationFrame(()=>{const c=getComputedStyle(document.documentElement).getPropertyValue('--bg').trim();P.cor(c,['manga','blocos','caderno'].includes(v))})}
const A={
  aba(b){if(pilha.at(-1).t===b.dataset.v)scrollTo({top:0,behavior:'smooth'});else vai(b.dataset.v)},ir(b){vai(b.dataset.v,b.dataset.id)},volta(){voltar()},'de-novo'(){aviso('Procurando o seu PC…');carregaT(1)},
  fjogo(b){est.jogo=b.dataset.v;est.mostra=24;desenha()},ftipo(b){est.tipo=b.dataset.v;desenha()},fmus(b){est.mus=b.dataset.v;desenha();carregaT()},flol(b){est.lol=b.dataset.v;est.mostra=24;desenha()},fnota(b){est.nota=b.dataset.v;desenha()},fadd(b){est.ak=b.dataset.v;est.ares=null;desenha()},'mais-c'(){est.mostra+=30;desenha()},'abre-s'(b){est['s'+b.dataset.v]=1;desenha()},
  abre(b){const i=D.inicio.itens.find(x=>x.id==b.dataset.id);P.abrir(link(i))},
  /* o que esta no PC abre no leitor; a ficha explica quando nao da, e o site so entra quando nao ha nada no PC */
  async continua(b){
    const i=D.inicio.itens.find(x=>x.id==b.dataset.id),k='caps/'+i.id,aqui=pilha.at(-1),site=()=>i.pc===undefined&&link(i)?P.abrir(link(i)):vai('obra',i.id);b.disabled=true;b.textContent='Abrindo…';
    try{const v=await doPc(k);if(pilha.at(-1)!==aqui)return;D[k]=v;delete Er[k];const r=lerDe(i);if(!r)return desenha(),site();r.acabou||r.pulou?vai('obra',i.id):vai('ler',r.a.k)}
    catch(e){if(e.barrado)return removido();if(pilha.at(-1)!==aqui)return;if(e.fora)fora=true;desenha();e.fora?vai('obra',i.id):site()}},
  async passo(b){const id=+b.dataset.id,i=D.inicio.itens.find(x=>x.id===id);b.disabled=true;const r=await tenta(()=>manda('passo/'+id,{d:+b.dataset.d}));b.disabled=false;if(!r)return;Object.assign(i,r,{updated:Date.now()/1000});V.inicio=0;if(+b.dataset.d>0&&i.kind!=='filme'&&!le(i))est.nota='ep';aviso(+b.dataset.d<0?'Voltou um.':r.status==='completo'?'Terminou! Dê a sua nota.':i.kind==='filme'?'Marcado.':`Marcado: ${i.kind==='serie'?`T${r.season} E`:le(i)?'capítulo ':'episódio '}${n1(r.progress)}.`);desenha()},
  async nota(b){const id=+b.dataset.id,n=+b.dataset.n,i=D.inicio.itens.find(x=>x.id===id),tira=b.getAttribute('aria-pressed')==='true',ep=est.nota==='ep'&&i.kind!=='filme'&&i.progress>0,te=i.kind==='serie'?i.season||1:1;const r=await tenta(()=>manda('nota/'+id,ep?{temp:te,num:i.progress,nota:tira?null:n}:{nota:tira?null:n}));if(!r)return;if(ep){const o=D['obra/'+id]??={notas:[]};o.notas=o.notas.filter(x=>!(x.temp===te&&x.num===i.progress));if(!tira)o.notas.push({temp:te,num:i.progress,nota:n});o.notas.sort((a,b)=>a.temp-b.temp||a.num-b.num)}else i.score=tira?null:n;desenha()},
  toca(){const v=$('#vid');v.paused?v.play().catch(()=>{}):v.pause()},async cheia(){const e=$('#pv');if(document.fullscreenElement)return document.exitFullscreen();try{await e.requestFullscreen();P.gira(true)}catch{}},
  async estrela(b){const c=D.clipes.clipes.find(x=>x.id===b.dataset.id),f=!c.fav;if(await tenta(()=>manda('estrela/'+c.id,{fav:f}))){c.fav=f;b.classList.toggle('on',f);b.setAttribute('aria-pressed',f);b.innerHTML=sv(I.star,22,f?1:0)+'Estrela'}},
  async enviar(b){const a=await tenta(()=>traz(b.dataset.id,b,'menor'));if(a)P.enviar(a,'')},async salvar(b){const a=await tenta(()=>traz(b.dataset.id,b,''));if(a)aviso(P.salvar(a,'')||'Salvo na galeria, no álbum Tsuzuku.')},
  escanear(){P.escanear()},'ler-dnv'(){ent={passo:'ler'};desenha()},cancela(){ent={passo:'ler'};desenha()},
  async poe(b){const x=est.ares[+b.dataset.n];b.disabled=true;const r=await tenta(()=>manda('poe',x));b.disabled=false;if(r){b.outerHTML='<small>Na estante</small>';aviso('Entrou na sua estante.');busca('inicio',1)}},
  atualiza(){P.atualizar()},async sair(b){if(!b.dataset.ok){b.dataset.ok=1;b.textContent='Toque de novo para sair';setTimeout(()=>{if(b.isConnected){delete b.dataset.ok;b.textContent='Sair deste celular'}},4000);return}b.disabled=true;await pede('POST','l/sair',{}).catch(()=>{});for(const k in D)delete D[k];soltaLeves();ent={passo:'ler'};vai('entrar',null,1)},
};
document.addEventListener('click',e=>{const b=e.target.closest('[data-a]');if(b&&!b.disabled)A[b.dataset.a]?.(b)});
document.addEventListener('input',e=>{if(e.target.id==='bq'){est.q=e.target.value;$('#br').innerHTML=achados()}else if(e.target.id==='aq')est.aq=e.target.value});
document.addEventListener('submit',async e=>{e.preventDefault();
  if(e.target.id==='fa'){document.activeElement?.blur();est.ares=0;$('#ar').innerHTML=resAdd();const r=await tenta(()=>manda('busca',{kind:est.ak||'anime',q:est.aq}));est.ares=r||null;const a=$('#ar');if(a)a.innerHTML=resAdd()}
  if(e.target.id==='fe'){const u=e.target.u.value,s=e.target.s.value;ent={...ent,u,indo:true,erro:''};desenha();try{const r=await pede('POST','l/entrar',{usuario:u,senha:s,nome:P.nome()});ent={passo:'espera',numero:r.numero};desenha();espera()}catch(x){ent={passo:x.code===401&&!x.barrado||x.code===429||x.code===409?'senha':'ler',nome:ent.nome,u,erro:x.message};desenha()}}});
document.addEventListener('fullscreenchange',()=>{if(!document.fullscreenElement)P.gira(false)});
/* voltou para o app: confere se mudou algo */
document.addEventListener('visibilitychange',()=>{if(document.hidden)$('#vid')?.pause();else if(pilha.length&&pilha.at(-1).t!=='entrar')carregaT(1)});
setInterval(()=>{if(!document.hidden&&pilha.length&&pilha.at(-1).t!=='ler'&&pilha.at(-1).t!=='entrar'&&!$('#vid'))carregaT(fora)},15000);
(async()=>{const e=await pede('GET','l/estado').catch(()=>null);if(e?.pc){pcNome=e.pc;const g=await pede('GET','g/inicio').catch(()=>null);if(g){D.inicio=g;V.inicio=0}veste();vai('inicio',null,1)}else{veste();vai('entrar',null,1)}window.pronto=true;if(window.lido){const l=window.lido;window.lido='';foiLido(l)}})();
