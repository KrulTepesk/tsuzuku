'use strict';
/* a aba LoL: draft, partida, runas e build, meus jogos. O motor fica no Rust; aqui e so a tela */
(()=>{
const RT={T:'Topo',J:'Selva',M:'Meio',B:'Atirador',S:'Suporte'},RO=Object.keys(RT),PF={T:'top',J:'jungle',M:'middle',B:'bottom',S:'utility'},PARA={T:'o topo',J:'a selva',M:'o meio',B:'atirador',S:'suporte'};
const ELO={IRON:'Ferro',BRONZE:'Bronze',SILVER:'Prata',GOLD:'Ouro',PLATINUM:'Platina',EMERALD:'Esmeralda',DIAMOND:'Diamante',MASTER:'Mestre',GRANDMASTER:'Grão-Mestre',CHALLENGER:'Desafiante'},ALTO=['MASTER','GRANDMASTER','CHALLENGER'];
const FILA={420:'Solo/duo',440:'Flex',400:'Normal',430:'Normal',480:'Rápida',490:'Rápida'};
const FT={1:['SummonerBoost','Purificar'],3:['SummonerExhaust','Exaustão'],4:['SummonerFlash','Flash'],6:['SummonerHaste','Fantasma'],7:['SummonerHeal','Curar'],11:['SummonerSmite','Golpear'],12:['SummonerTeleport','Teleporte'],14:['SummonerDot','Incendiar'],21:['SummonerBarrier','Barreira']};
const FR={5008:['AdaptiveForce','Força Adaptativa'],5005:['AttackSpeed','Velocidade de Ataque'],5007:['CDRScaling','Aceleração de Habilidade'],5010:['MovementSpeed','Velocidade de Movimento'],5001:['HealthPlus','Vida por nível'],5011:['HealthScaling','Vida'],5013:['Tenacity','Tenacidade e Resistência à Lentidão']},FRL=[[5008,5005,5007],[5008,5010,5001],[5011,5013,5001]];
const APE={gp:'gangplank',mf:'missfortune',tf:'twistedfate',j4:'jarvaniv',asol:'aurelionsol',wu:'monkeyking',wukong:'monkeyking',yi:'masteryi',mundo:'drmundo',tk:'tahmkench',cait:'caitlyn',cass:'cassiopeia',kata:'katarina',morde:'mordekaiser',lb:'leblanc',ww:'warwick',vlad:'vladimir',heca:'hecarim',noc:'nocturne',trynda:'tryndamere',sera:'seraphine',fiddle:'fiddlesticks',blitz:'blitzcrank',naut:'nautilus',ali:'alistar',ez:'ezreal',kog:'kogmaw',trist:'tristana',malz:'malzahar',aurelion:'aurelionsol',lee:'leesin',xin:'xinzhao',eve:'evelynn',liss:'lissandra',ori:'orianna',zil:'zilean',voli:'volibear',panth:'pantheon',sej:'sejuani',raka:'soraka'};
const SERV={br1:'Brasil',la1:'América Latina Norte',la2:'América Latina Sul',na1:'América do Norte',euw1:'Europa Oeste',eun1:'Europa Nórdica e Leste',tr1:'Turquia',ru:'Rússia',me1:'Oriente Médio',kr:'Coreia',jp1:'Japão',oc1:'Oceania',sg2:'Sudeste Asiático',tw2:'Taiwan',vn2:'Vietnã'};
const PQ={gank:'Pego por mais de um inimigo',alone:'Longe do time, no lado inimigo',objective:'Logo antes de um objetivo do inimigo',bounty:'Entregou recompensa'},CONF=['muito baixa','baixa','média','alta'];
const TB={draft:'Draft',live:'Partida',build:'Runas e build',games:'Meus jogos'};
let S={},D=null,C={},R={},ST={},tb='',hab={},pediu=0;
let F={role:'S',allies:{},foes:{},bans:[]},sel=['foes','S'],esc_=false,q='',todos=false,foco='',linhas=null,dres=null;
let B={champ:'',role:'S'},bres=null,src='elo',pgR=-1,bq='';
let G={role:'',ranked:false},gres=null,sub='lista',quente='',most=20,lv=null;
const api=(rota,corpo)=>call('lol_pede',{rota,corpo:corpo??null});
const norm=s=>s.normalize('NFD').replace(/[^\w]/g,'').toLowerCase(),num=(x,d=1)=>Number(x).toLocaleString('pt-BR',{minimumFractionDigits:d,maximumFractionDigits:d}),int=x=>Math.round(x).toLocaleString('pt-BR'),pc=(w,n)=>n?Math.round(100*w/n)+'%':'',p1=x=>num(x*100)+'%',ms=s=>Math.floor(s/60)+':'+String(Math.round(s%60)).padStart(2,'0'),dm=t=>new Date(t).toLocaleDateString('pt-BR',{day:'2-digit',month:'2-digit'});
const nm=k=>C[k]?.name||k,kk=n=>n>=1e6?num(n/1e6)+' mi':n>=1000?int(n/1000)+' mil':int(n);
const conn=()=>S.hasKey&&S.riotId;

/* ---------- icones: todos da Riot, guardados no PC ---------- */
const U=navigator.userAgent.includes('Windows')?'http://lol.localhost/':'lol://localhost/';
const ic=(src,s,d,cls='',alt='')=>`<span class="ic ${cls}" style="--s:${s}px"${d?` data-d="${esc(d)}"`:''}><img src="${U}${esc(src)}" alt="${esc(alt)}" loading="lazy" decoding="async"></span>`;
const pic=(k,s=40,cls='')=>C[k]?ic(`champion/${C[k].alias}.png`,s,'c:'+k,'cp '+cls,nm(k)):`<span class="ic cp ${cls}" style="--s:${s}px"></span>`;
const iti=(id,s=36)=>ic(`item/${id}.png`,s,'i:'+id,'',D.items[id]?.name||'');
const fei=(k,s=36)=>k?String(k).split(',').map(i=>FT[i]?ic(`spell/${FT[i][0]}.png`,s,'f:'+i,'',FT[i][1]):'').join(''):'';
const run=(r,s=34,on=true)=>r?ic('rune/'+r.icon,s,'r:'+r.id,'ru '+(on?'on':''),on?r.name:''):'';
const frg=(id,s=24,on=true)=>FR[id]?ic(`rune/perk-images/StatMods/StatMods${FR[id][0]}Icon.png`,s,'g:'+id,'ru '+(on?'on':''),on?FR[id][1]:''):'';
const rot=(r,s=18)=>`<span class="ic rt" style="--s:${s}px"><img src="${U}pos/${PF[r]}-light.svg" alt=""></span>`;
const elo=(t,s=26)=>ELO[t]?`<span class="ic rt" style="--s:${s}px"><img src="${U}tier/${t.toLowerCase()}.svg" alt=""></span>`:'';
const art=(k,g)=>C[k]?`background-image:url(${U}${g?'art':'thumb'}/${C[k].alias}_0.jpg)`:'';
const habs=(k,s=40,ord='')=>(hab[k]||[]).map(h=>{const n=ord.indexOf(h.k);return`<span class="hb">${ic(h.img,s,`h:${k}:${h.k}`,'',h.nome)}<b>${h.k}</b>${ord&&n>=0?`<small>${n+1}ª</small>`:''}</span>`}).join('');
const cf=c=>c==null||c<0?'':`<span class="cnf" data-c="${c}" role="img" aria-label="confiança ${CONF[c]}" title="Confiança ${CONF[c]}, pela quantidade de partidas"><i></i><i></i><i></i></span>`;
const conf_=x=>{const n=x.n,p=n?x.w/n:0,z=1.96,m=n?z/(1+z*z/n)*Math.sqrt(p*(1-p)/n+z*z/(4*n*n)):1;return m<=.04?3:m<=.08?2:m<=.16?1:0};
/* sem internet na primeira vez o icone falta: tenta de novo sozinho */
document.addEventListener('error',e=>{const t=e.target,s=t.src||'';if(t.tagName!=='IMG'||!s.startsWith(U))return;const n=+(t.dataset.n||0)+1;t.dataset.n=n;t.style.visibility='hidden';if(n<8)setTimeout(()=>{if(t.isConnected){t.src='';t.src=s.split('?')[0]+'?'+n}},n*4000)},true);
document.addEventListener('load',e=>{const t=e.target;if(t.tagName==='IMG'&&t.style.visibility&&t.src.startsWith(U))t.style.visibility=''},true);

/* ---------- o que cada coisa faz, ao passar o mouse ---------- */
let dica,dicaT;
function textoD(d){
  const [k,a,b]=d.split(':');
  if(k==='c')return C[a]&&[nm(a),C[a].pos?[...C[a].pos].map(r=>RT[r]).join(', '):''];
  if(k==='i'){const i=D.items[a];return i&&[i.name,i.txt,i.gold?int(i.gold)+' de ouro':'']}
  if(k==='r')return R[a]&&[R[a].name,R[a].txt];
  if(k==='g')return[FR[a][1],''];
  if(k==='f')return[ST[a]?.nome||FT[a][1],ST[a]?.txt];
  if(k==='h'){const h=(hab[a]||[]).find(x=>x.k===b);return h&&[h.nome,h.txt,b==='P'?'Passiva':'Tecla '+b]}
}
function mostraD(e){
  const t=e.target.closest?.('[data-d]');clearTimeout(dicaT);if(!t||!D){if(dica)dica.hidden=true;return}
  dicaT=setTimeout(()=>{
    const x=textoD(t.dataset.d);if(!x||!t.isConnected)return;
    if(!dica){dica=document.createElement('div');dica.id='dica';dica.setAttribute('popover','manual')}
    /* dentro de um dialogo aberto ela precisa estar no dialogo para aparecer por cima */
    (t.closest('dialog')||document.body).append(dica);
    dica.innerHTML=`<b>${esc(x[0])}</b>${x[2]?`<small>${esc(x[2])}</small>`:''}${x[1]?`<p>${esc(x[1])}</p>`:''}`;dica.hidden=false;
    const r=t.getBoundingClientRect(),w=dica.offsetWidth,h=dica.offsetHeight;
    dica.style.left=Math.max(8,Math.min(innerWidth-w-8,r.left+r.width/2-w/2))+'px';dica.style.top=(r.top-h-8>8?r.top-h-8:Math.min(innerHeight-h-8,r.bottom+8))+'px';
  },180);
}
document.addEventListener('pointerover',mostraD);document.addEventListener('scroll',()=>{clearTimeout(dicaT);if(dica)dica.hidden=true},true);

/* ---------- moldura ---------- */
const solo=()=>(S.leagues||[]).find(l=>l.queue==='RANKED_SOLO_5x5'),eloN=l=>`${ELO[l.tier]||l.tier}${ALTO.includes(l.tier)?'':' '+l.rank}`;
function topo_(){
  const l=solo();
  return`<div class="topo"><h1>League of Legends</h1><div class="linha">${conn()&&l?`<span class="eu_">${elo(l.tier,34)}<span><b>${eloN(l)}</b><small>${l.lp} PdL</small></span></span>`:''}<button class="bt" data-a="l-tab" data-v="cfg" ${tb==='cfg'?'aria-pressed="true"':''}>Conta e ajustes</button></div></div>
  <div class="chips abas">${Object.entries(TB).map(([k,t])=>`<button data-a="l-tab" data-v="${k}" aria-pressed="${k===tb}">${t}${k==='live'&&S.liveId?'<i class="vivo" title="Partida em andamento"></i>':''}</button>`).join('')}</div>${recado()}`;
}
function recado(){
  const r=(t,b='')=>`<p class="rec_">${t}${b}</p>`;
  if(S.staticError&&!S.ready)return r(esc(cap(S.staticError))+'. Tentando de novo.');
  if(S.antigo)return r('O Last Pick está aberto. Os dois juntos dividem o limite da sua chave, então a coleta daqui espera ele fechar.');
  if(S.error)return r(esc(cap(S.error)),S.keyBad&&tb!=='cfg'?' <button class="lk" data-a="l-tab" data-v="cfg">Trocar a chave</button>':'');
  if(S.ready&&!conn()&&tb!=='cfg')return r('Falta conectar com a Riot para ver suas partidas e as estatísticas do seu elo.',' <button class="lk" data-a="l-tab" data-v="cfg">Conectar</button>');
  return'';
}
async function base(){
  if(!S.platform){S=await api('state');if(S.ui?.role in RT){F.role=S.ui.role;sel=['foes',F.role]}B.role=F.role}
  if(!D&&S.ready){
    D=await api('static');C=Object.fromEntries(D.champs.map(c=>[c.key,c]));R={};for(const s of D.runes){R[s.id]=s;for(const l of s.slots)for(const r of l)R[r.id]=r}
    api('spells').then(v=>ST=v).catch(()=>{});
    const p=(S.styles?.[F.role]||'').replace(/^champ:/,'');B.champ=C[p]?p:C.seraphine?'seraphine':D.champs[0].key;
  }
  if(!tb)tb=conn()||S.hasKey?S.liveId?'live':'games':'cfg';
}
const pegaHab=async k=>{if(k&&!hab[k]){try{hab[k]=await api('skills?champ='+encodeURIComponent(k))}catch{hab[k]=null}}};
/* so pede de novo quando algo mudou */
const mem={};async function novo(n,k,fn){if(mem[n]!==k){const v=await fn();mem[n]=k;return v}}
V.lol=async()=>{
  await base();vigia();
  if(!D)return`<div class="lol">${topo_()}<div class="vazio"><h2 style="margin:0">Baixando os dados do patch</h2><p style="margin-bottom:0">Campeões, itens e runas vêm da Riot e ficam guardados no seu PC. É só na primeira vez de cada patch.</p></div></div>`;
  return`<div class="lol">${topo_()}${await({draft,live,build,games,cfg})[tb]()}</div>`;
};
const quero=t=>{tb=t;return pag==='lol'?render().then(()=>{$('#main').scrollTop=0}):vai('lol')};

/* ---------- draft ---------- */
const guarda=(k,v)=>{S.ui={...S.ui,[k]:v};api('config',{ui:{[k]:v}}).catch(()=>{})};
const acha=(t,l=D.champs)=>{const x=norm(t);return l.map(c=>{const n=norm(c.name);return[APE[x]===c.key||n===x?0:n.startsWith(x)||c.key.startsWith(x)?1:n.includes(x)?2:9,c]}).filter(a=>a[0]<9).sort((a,b)=>a[0]-b[0]).map(a=>a[1])};
const lista=()=>{const r=sel[0]==='bans'?'':sel[1];return norm(q)?acha(q):D.champs.filter(c=>todos||!r||c.pos.includes(r))};
function poe(k){
  for(const t of['allies','foes'])for(const r in F[t])if(F[t][r]===k)delete F[t][r];
  F.bans=F.bans.filter(b=>b!==k);
  if(sel[0]==='bans'){if(F.bans.length<10)F.bans.push(k)}
  else{F[sel[0]][sel[1]]=k;const o=[...RO.map(r=>['foes',r]),...RO.map(r=>['allies',r])],i=o.findIndex(x=>x[0]===sel[0]&&x[1]===sel[1]);
    sel=o.slice(i+1).concat(o.slice(0,i+1)).find(x=>!F[x[0]][x[1]]&&!(x[0]==='allies'&&x[1]===F.role))||sel}
  esc_=false;q='';
}
const poeRota=r=>{F.role=r;guarda('role',r);if(sel[0]!=='bans'&&!esc_)sel=['foes',r]};
const bons=(p,n)=>p.reasons.filter(r=>p.n<30||!r.text.includes('de vitória no seu elo em')).slice(0,n);
const vaga=(t,r)=>{const k=F[t][r],eu=t==='allies'&&r===F.role;return`<button class="sl ${eu?'me':''} ${k?'':'no'}" data-a="l-vaga" data-v="${t}:${r}" aria-pressed="${(esc_||!!q)&&sel[0]===t&&sel[1]===r}">${k?pic(k,42):`<span class="ic cp vz" style="--s:42px">${rot(r,22)}</span>`}<span><b>${k?esc(nm(k)):'Escolher'}</b><small>${rot(r,15)}${RT[r]}${eu?' (você)':''}</small></span></button>`};
/* antes da partida: o que as suas partidas dizem deste campeao e deste oponente */
async function antesH(meu,op,role){
  if(!S.games||!(meu||op))return'';
  let M;try{M=(await jogosDe('',false)).matches}catch{return''}
  const C_=meu?M.filter(m=>m.champ===meu&&m.role===role):[],O_=op?M.filter(m=>m.opp===op):[],na=M.filter(m=>m.role===role),pouco=C_.length<3,base=pouco?na:C_,vi=l=>l.filter(m=>m.win).length,md=(l,k)=>num(l.reduce((t,m)=>t+m[k],0)/l.length,1);
  if(!base.length&&!O_.length)return'';
  const caixa=(a,t,l,z)=>`<div class="an_">${pic(a,40)}<div><small>${t}</small>${l.length?`<b>${vi(l)} de ${l.length}</b><span class="mute">${vi(l)===1?'vitória':'vitórias'}, ${md(l,'k')} / ${md(l,'d')} / ${md(l,'a')} em média</span>`:`<span class="mute">${z}</span>`}</div></div>`;
  const cf_={};for(const m of base)for(const f of m.flags||[])if(f!=='lead'&&D.flags[f])cf_[f]=(cf_[f]||0)+1;
  const e=Object.entries(cf_).sort((a,b)=>b[1]-a[1])[0],er=e&&e[1]>=2&&e[1]>=base.length*.3?e:null,mo=motivos(base),onde=pouco?`de ${RT[role].toLowerCase()}`:`com ${esc(nm(meu))}`;
  const an=[...new Set([...O_,...C_])].filter(m=>S.notes?.['jogo:'+m.id]).sort((a,b)=>b.when-a.when)[0];
  return`<div class="cx ant"><b class="tt">Antes da partida</b><div class="ans">${meu?caixa(meu,`Você de ${esc(nm(meu))}`,C_,'Nenhuma partida sua com ele nesta rota.'):''}${op?caixa(op,`Você contra ${esc(nm(op))}`,O_,'Você ainda não enfrentou.'):''}</div>
    ${er?`<div class="nt_"><b>Evite: ${esc(D.flags[er[0]].Title.replace(/^./,c=>c.toLowerCase()))}</b><p>Aconteceu em ${er[1]} das suas ${base.length} partidas ${onde}. ${esc(D.flags[er[0]].Tip)}</p></div>`:base.length>=3?`<p class="mute">Nenhum erro se repete nas suas ${base.length} partidas ${onde}.</p>`:''}
    ${mo.tot>=5&&mo.top?`<p class="nt_">Nas mortes que você marcou, a causa mais comum é ${MOT[mo.top[0]].toLowerCase()}: ${mo.top[1]} de ${mo.tot}.</p>`:''}
    ${an?`<p class="nt_">Sua anotação de ${dm(an.when)}, de ${esc(nm(an.champ))} contra ${esc(nm(an.opp))}: ${esc(S.notes['jogo:'+an.id])}</p>`:''}
    ${(meu&&C_.length&&C_.length<5)||(O_.length&&O_.length<5)?'<p class="mute pq_">Com menos de 5 partidas, o resultado ainda pode ser sorte.</p>':''}</div>`;
}
async function draft(){
  const v=await novo('draft',JSON.stringify([F,S.games,S.eloGames/25|0]),()=>api('draft',F));if(v)dres=v;
  const meu=F.allies[F.role],top=dres.picks.slice(0,8),h=top.find(p=>p.champ===foco)||top.find(p=>p.champ===meu)||top[0],ab=esc_||!!q,us=new Set([...Object.values(F.allies),...Object.values(F.foes),...F.bans]),op=F.foes[F.role],ro=sel[0]==='bans'?'':sel[1],l=ab?lista():[];
  const antes=ab?'':await antesH(meu,op,F.role),usa=meu?await kitDe(meu,F.role,F.foes):'';
  const escolhe=()=>`<div class="topo" style="align-items:center"><h2 style="margin:0">${sel[0]==='bans'?'Quem foi banido?':`${RT[ro]} ${sel[0]==='foes'?'inimigo':'do seu time'}`}</h2><div class="linha">${ro&&!q?`<button class="lk" data-a="l-todos">${todos?`Só os de ${RT[ro].toLowerCase()}`:'Ver todos'}</button>`:''}${ro&&F[sel[0]][ro]?'<button class="lk" data-a="l-tira">Deixar vazio</button>':''}<button class="lk" data-a="l-fecha">Fechar</button></div></div>
    ${l.length?`<div class="gc">${l.map((c,i)=>`<button data-a="l-poe" data-v="${c.key}" class="${q&&!i?'pri':''}" ${us.has(c.key)&&!q?'disabled':''}>${pic(c.key,48)}<span>${esc(c.name)}</span></button>`).join('')}</div>`:'<p class="mute" style="margin-top:14px">Nenhum campeão com esse nome.</p>'}`;
  const opcoes=()=>!h?'<p>Nenhuma opção disponível.</p>':`${antes}<h2>Opções para ${PARA[F.role]}</h2>
    <div class="st"><i class="arte" style="${art(h.champ,1)}"></i><div><h3>${esc(nm(h.champ))}</h3><ul>${bons(h,5).map(r=>`<li class="${r.pts<0?'neg':''}">${esc(r.text)}${cf(r.conf)}</li>`).join('')||'<li>Joga bem nesta rota</li>'}</ul></div>
      <div class="big">${h.n>=30?`<b>${p1(h.wr)}</b><span>no seu elo<br>${pl(h.n,'jogo','jogos')}${cf(h.conf)}</span>`:h.myN?`<b>${h.myW} de ${h.myN}</b><span>vitórias suas com ele</span>`:''}</div>
      <div class="ac">${meu===h.champ?'<span class="ja_">Seu campeão</span>':`<button class="bt p" data-a="l-meu" data-v="${h.champ}">Marcar no meu time</button>`}<button class="bt" data-a="l-build" data-v="${h.champ}">Runas e build</button></div></div>
    ${usa}
    <div class="oqs">${top.filter(p=>p!==h).slice(0,6).map(p=>{const m=bons(p,1)[0];return`<button class="oq" data-a="l-foco" data-v="${p.champ}">${pic(p.champ,40)}<b>${esc(nm(p.champ))}</b><span class="${m?.pts<0?'neg':''}">${esc(m?.text||'')}</span><em>${p.n>=30?`<strong>${p1(p.wr)}</strong><small>${pl(p.n,'jogo','jogos')}</small>`:p.myN?`<strong>${p.myW} de ${p.myN}</strong><small>suas</small>`:''}</em></button>`}).join('')}</div>
    <p class="mute pe_">${S.eloGames<300?`${S.hasKey?`Ainda juntando partidas do seu elo (${int(S.eloGames)} de 300). Por enquanto, `:'Sem a chave da Riot, '}as sugestões usam a composição, o seu estilo e o que você já jogou.`:S.model?.learned?`Em ${int(S.model.testN)} partidas de teste, só o draft apontou o vencedor em ${p1(S.model.acc)}. O jogo decide muito mais.`:`Com base em ${int(S.eloGames)} partidas do seu elo.`}</p>`;
  return`<div class="dr"><section><h2>Seu time</h2>${RO.map(r=>vaga('allies',r)).join('')}${dres.bans.length?`<h2 class="h_">Vale banir</h2><div class="vb">${dres.bans.map(b=>`<div>${pic(b.champ,34)}<span><b>${esc(nm(b.champ))}</b><small>${esc(b.text)}</small></span></div>`).join('')}</div>`:''}</section>
  <section class="mid"><div class="chips rts" role="group" aria-label="Sua rota">${RO.map(r=>`<button data-a="l-rota" data-v="${r}" aria-pressed="${r===F.role}">${rot(r)}${RT[r]}</button>`).join('')}</div>
    <div class="bs"><input data-lo="q" value="${esc(q)}" placeholder="${sel[0]==='bans'?'Campeão banido':`${RT[ro]} ${sel[0]==='foes'?'inimigo':'do seu time'}`}" autocomplete="off" spellcheck="false" aria-label="Buscar campeão"><button class="bt" data-a="l-print" title="Na janela do LoL, aperte Alt+PrtSc. Depois clique aqui ou use Ctrl+V.">Ler print</button><button class="bt" data-a="l-banir" aria-pressed="${sel[0]==='bans'}">Banir</button><button class="bt" data-a="l-limpa">Limpar</button></div>
    ${F.bans.length?`<div class="bns"><span class="mute">Banidos</span>${F.bans.map(k=>`<button data-a="l-desban" data-v="${k}" aria-label="Tirar ${esc(nm(k))} dos banidos">${pic(k,30)}</button>`).join('')}</div>`:''}
    ${linhas&&linhas.me<0?`<div class="cx"><b>Qual destes é você?</b><div class="linha" style="margin-top:10px">${linhas.allyRows.map((k,i)=>`<button class="bt" data-a="l-sou" data-v="${i}">${k?pic(k,26):''}${k?esc(nm(k)):`${i+1}ª linha`}</button>`).join('')}</div></div>`:''}
    ${ab?escolhe():opcoes()}</section>
  <section><h2>Time inimigo</h2>${RO.map(r=>vaga('foes',r)).join('')}
    ${!Object.keys(F.foes).length?`<h2 class="h_">Preencher rápido</h2><p class="mute">Na janela do LoL, aperte Alt+PrtSc. Volte aqui e use Ctrl+V: os campeões, os banimentos e a sua rota entram sozinhos.</p>${S.client?`<p class="mute" style="margin-top:8px">${S.clientSt==='on'?'Cliente do LoL conectado: a seleção entra aqui sozinha.':'Abra o cliente do LoL: a seleção entra aqui sozinha.'}</p>`:'<p style="margin-top:8px"><button class="lk" data-a="l-tab" data-v="cfg">Preencher sem print</button></p>'}`:''}
    ${dres.notes.length?`<h2 class="h_">Composição</h2>${dres.notes.map(n=>`<p class="nt_">${esc(n)}</p>`).join('')}`:''}
    ${op?nota('vs:'+op,`Sua nota contra ${esc(nm(op))}`,'Ex.: respeitar o nível 2'):''}</section></div>`;
}
const nota=(k,t,p)=>`<h2 class="h_">${t}</h2><textarea data-lo="nota" data-k="${esc(k)}" placeholder="${p}">${esc(S.notes?.[k]||'')}</textarea>`;

/* ---------- runas e itens, no draft e na partida ---------- */
/* o motor escolhe a combinacao; aqui so diz por que */
const parR=k=>{const v=k.split(',');return[R[v[1]],R[v[5]]]},nomeR=k=>{const [a,b]=parR(k);return a?`${a.name} com ${b?.name||''}`:'Página'};
function porque(p,onde){
  const g=p.groups;if(!g.length)return'';
  const n=g.reduce((a,x)=>a+x.n,0);let t='';
  if(onde!=='elo')return'';
  if(p.by==='vence')t='Vence mais que as outras com folga.';
  else if(p.by==='pros')t=n<60?'Ainda há poucos jogos dele no seu elo, então vale a escolha dos pros.':'No seu elo, a diferença entre as primeiras ainda pode ser sorte, então vale a escolha dos pros.';
  else t=g.length>1?'Entre as que mais vencem no seu elo, é a mais usada.':'É a mais usada no seu elo.';
  if(p.proKey&&nomeR(p.proKey)!==nomeR(g[0].key)){const x=g.find(y=>nomeR(y.key)===nomeR(p.proKey));t+=` Os pros preferem ${esc(nomeR(p.proKey))}${x&&x.n>=20?`, que no seu elo venceu ${pc(x.w,x.n)} em ${pl(x.n,'jogo','jogos')}`:''}.`}
  return t;
}
/* no empate entre itens, vale o que os pros fazem na mesma altura da partida */
function ordem(by,pr){
  const ja=new Set();return by.slots.map((v,i)=>{
    let x=v.find(y=>!ja.has(y.id)),pro=false;
    const q=pr?.n>=5&&pr.slots[i]?.find(y=>!ja.has(y.id));
    if(x&&q&&q.pick>=.4&&q.id!==x.id&&!(x.sure&&x.diff>0)){const y=v.find(z=>z.id===q.id);if(y&&!(y.sure&&y.diff<0)){x=y;pro=true}}
    if(x)ja.add(x.id);return x&&{...x,pro};
  }).filter(Boolean);
}
function arvore(key,s=32){
  const v=key.split(',').map(Number),a=D.runes.find(x=>x.id===v[0]),b=D.runes.find(x=>x.id===v[5]);if(!a||!b)return'<p class="mute">Página de runas de um patch antigo.</p>';
  const on=new Set(v),li=(l,g)=>`<div class="rl ${g?'g':''}">${l.map(r=>run(r,g?s*1.35:s,on.has(r.id))).join('')}</div>`,ns=x=>x.slots.flat().filter(r=>on.has(r.id)).map(r=>esc(r.name)).join(', ');
  return`<div class="av_"><div><h3>${run(a,26)}${esc(a.name)}</h3>${a.slots.map((l,i)=>li(l,!i)).join('')}<p class="mute">${ns(a)}</p></div><div><h3>${run(b,26)}${esc(b.name)}</h3>${b.slots.slice(1).map(l=>li(l)).join('')}<p class="mute">${ns(b)}</p><div class="fr_">${FRL.map((l,i)=>`<div class="rl">${l.map(x=>frg(x,24,v[8+i]===x)).join('')}</div>`).join('')}</div></div></div>`;
}
const kits=new Map();let proT=0;
async function buildDe(champ,role,foes,pros=false){
  const k=JSON.stringify([champ,role,foes,S.eloGames/50|0,S.games,pros]);
  if(!kits.has(k)){
    const v=await api('build',{champ,role,foes,pros});
    /* os pros ainda estao chegando: olha de novo daqui a pouco */
    if(v.prosSt.loading){if(!proT)proT=setTimeout(()=>{proT=0;if(pag==='lol'&&tb!=='games'&&tb!=='cfg')tenta(render)},2200);return v}
    kits.set(k,v);if(kits.size>30)kits.delete(kits.keys().next().value)}
  return kits.get(k);
}
const letras=k=>k.split('');
async function kitDe(champ,role,foes){
  let b;try{b=await buildDe(champ,role,foes)}catch{return''}await pegaHab(champ);
  const m=b.elo.n<10&&b.mine.n>b.elo.n&&!b.pros.n,s=m?b.mine:b.elo,by=m?b.myBuy:b.buy,pk=m?b.myPick:b.pick,p=pk.groups[0];
  if(!p)return`<div class="cx"><b>Runas para ${esc(nm(champ))}</b><p class="mute">${b.prosSt.loading?'Buscando as partidas dos pros.':S.hasKey?'Ainda não há partidas dele nesta rota na coleta. O app dá prioridade aos campeões que você escolhe.':'Conecte com a Riot para juntar partidas do seu elo.'}</p></div>`;
  const so=by.n>=5?by:b.proBuy,its=ordem(by.n>=5?by:b.proBuy,by.n>=5?b.proBuy:null),sp=s.spells[0]||b.pros.spells[0],bl=(t,h)=>h?`<div><h3>${t}</h3><div class="linha">${h}</div></div>`:'';
  return`<div class="cx kit"><div class="topo" style="align-items:center"><div><b class="tt">Runas e itens de ${esc(nm(champ))}</b><p class="mute">${esc(nomeR(p.key))}${p.n?`: ${pc(p.w,p.n)} em ${pl(p.n,'jogo','jogos')}${m?' seus':' do seu elo'}`:''}. ${m?'':porque(pk,'elo')}</p></div><button class="bt" data-a="l-build" data-v="${champ}" data-r="${role}">Ver tudo</button></div>
    <div class="kg">${arvore(p.key,28)}<div class="kr">${bl('Feitiços',sp?fei(sp.key,38):'')}${bl('Começo',so.starts[0]?so.starts[0].key.split(',').map(x=>iti(+x,34)).join(''):'')}${so.n>=5?bl('Itens, em ordem',its.map(x=>`<span class="ipr">${iti(x.id,38)}${x.pro?'<small>pros</small>':''}</span>`).join(''))+bl('Botas',so.boots[0]?iti(so.boots[0].id,38):'')+bl('Habilidades',so.skills[0]?hab[champ]?habs(champ,36,so.skills[0].key):esc(letras(so.skills[0].key).join(', ')):''):''}</div></div></div>`;
}

/* ---------- partida ---------- */
function jog(p,dir,parc){
  if(!p)return'<div class="lp"></div>';
  const n=p.w+p.l,com=p.recent.filter(x=>x.champ===p.champ),ti=p.hidden?`<b>Nome oculto</b><small>${parc?'Esperando a Riot':'Sem dados'}</small>`:`<b class="el">${elo(p.tier,24)}${p.tier?`${ELO[p.tier]||p.tier}${ALTO.includes(p.tier)?'':' '+p.rank}`:p.loaded?S.hasKey?'Sem elo':'Falta a chave':'Buscando'}</b><small>${[n?`${pc(p.w,n)} em ${int(n)}`:'',p.mastery?kk(p.mastery)+' de maestria':p.loaded&&S.hasKey?'Primeiros jogos com ele':''].filter(Boolean).join(', ')}</small>`;
  const ab=p.id&&!p.hidden?` role="button" tabindex="0" data-a="l-jog" data-id="${esc(p.id)}" data-n="${esc(p.name)}" data-v="${p.champ}" aria-label="Ver o histórico de ${esc(p.name.split('#')[0]||nm(p.champ))}"`:'';
  return`<div class="lp ${dir?'r':''} ${p.me?'eu':''}"${ab}>${pic(p.champ,50)}<div class="n_"><b>${esc(nm(p.champ))}</b><small title="${esc(p.name)}">${p.hidden?parc?RT[p.role]:'Oculto':p.me?'Você':esc(p.name.split('#')[0])}</small><span class="fs">${fei(p.spells,20)}</span></div><div>${ti}
    <div class="rc" role="img" aria-label="${p.recent.filter(x=>x.win).length} vitórias nas últimas ${p.recent.length}">${p.recent.map(x=>`<span class="${x.win?'w':''}" title="${esc(nm(x.champ))}, ${x.k}/${x.d}/${x.a}, ${x.win?'vitória':'derrota'}">${pic(x.champ,20)}</span>`).join('')}</div>${com.length?`<small>Com ele em ${com.length} dos últimos ${p.recent.length}</small>`:''}</div></div>`;
}
const pausaH=()=>S.pausa&&!S.liveId&&S.ui?.pausa!==S.pausa.id?`<div class="cx pau" role="status"><div><b class="tt">${esc(S.pausa.title)}</b><p>${esc(S.pausa.text)}</p></div><button class="bt" data-a="l-npausa">Entendi</button></div>`:'';
const metaC=(g,troca)=>!g?'':`<div class="mt_"><div><small>Sua meta agora</small><b>${esc(g.text)}</b><p class="mute">${esc(g.tip)}</p></div><div><span class="gd" role="img" aria-label="${g.streak} de 3 seguidas">${[0,1,2].map(i=>`<i class="${i<g.streak?'on':''}"></i>`).join('')}</span><small>${g.of?`Cumprida em ${g.hits} de ${pl(g.of,'partida','partidas')}`:'Começa na próxima partida'}</small>${troca?'<button class="lk" data-a="l-meta">Trocar meta</button>':''}</div></div>`;
const forma=(m,n=20)=>`<div class="fm" role="img" aria-label="${m.slice(0,n).filter(x=>x.win).length} vitórias nas últimas ${Math.min(n,m.length)}">${m.slice(0,n).reverse().map(x=>`<i class="${x.win?'w':''}" title="${esc(nm(x.champ))}: ${x.win?'vitória':'derrota'}"></i>`).join('')}</div>`;
async function live(){
  lv=await api('live');const j=lv;
  if(!j.live){
    let m=null;if(conn()&&S.games)try{m=await jogosDe('',false)}catch{}
    const u=m?.matches||[],cs=m?.analysis.champs||[];
    return`${pausaH()}<div class="esp">${u[0]?`<i class="arte" style="${art(cs[0]?.champ||u[0].champ,1)}"></i>`:''}<div><h2 style="margin:0">${j.msg?'Partida escondida':'Pronto para a próxima'}</h2><p>${esc(j.msg||'')||(S.noLive&&!S.hasKey?'Ligue o reconhecimento em Conta e ajustes.':'Quando a partida começar, os dez campeões, os elos e as suas runas aparecem aqui sozinhos.')}</p>
      ${u.length?`<div class="linha" style="gap:14px;margin-bottom:16px">${forma(u)}<span class="mute">${u.slice(0,20).filter(x=>x.win).length} vitórias nas últimas ${Math.min(20,u.length)}</span></div>`:''}
      ${S.hasKey?`<div class="linha"><button class="bt p" data-a="l-confere">Conferir agora</button>${j.at?`<span class="mute">Última consulta às ${new Date(j.at).toLocaleTimeString('pt-BR',{hour:'2-digit',minute:'2-digit'})}</span>`:''}</div>`:'<button class="bt p" data-a="l-tab" data-v="cfg">Conectar com a Riot</button>'}</div></div>
      ${metaC(S.goal,true)}${cs.length?`<h2>Seus campeões</h2><div class="cc_">${cs.slice(0,6).map(c=>`<button data-a="l-build" data-v="${c.champ}" data-r="${(C[c.champ]?.pos||'S')[0]}"><i class="arte" style="${art(c.champ)}"></i><b>${esc(nm(c.champ))}</b><small>${pc(c.w,c.n)} em ${pl(c.n,'jogo','jogos')}</small></button>`).join('')}</div>`:''}`;
  }
  const L=j.live,de=(a,r)=>L.players.find(p=>p.ally===a&&p.role===r),eu=L.players.find(p=>p.me),op=eu&&de(false,eu.role),oc=L.players.filter(p=>p.hidden).length;
  const inf=L.partial?`Campeões e rotas informados pelo próprio jogo. ${esc(j.msg||'')||(S.hasKey?L.loading?'Ainda buscando elo e jogos recentes, seu oponente de rota primeiro.':'':'Conecte com a Riot para ver elo e jogos recentes.')}`:`Dados públicos de antes da partida. Clique em um jogador para ver o histórico dele.${L.loading?' Ainda buscando os jogos recentes, seu oponente de rota primeiro.':''}`;
  return`<h2 class="mn_">${eu?`Você está de ${esc(nm(eu.champ))}, ${RT[eu.role].toLowerCase()}${op?`, contra ${esc(nm(op.champ))}`:''}`:`${FILA[L.queue]||'Partida'} em andamento`}</h2><p class="mute">${inf}${L.unknown?' Você está com o nome oculto, então não dá para saber qual lado é o seu: o time azul está à esquerda.':''}</p>
    ${L.partial&&oc>1?`<div class="cx"><b>Faltam os dados dos outros jogadores</b><p class="mute">A Riot ainda não entregou esta partida pela sua conta. ${S.client?'O app também está perguntando pelos outros jogadores dela, a cada minuto.':'O app pode procurar a mesma partida pelos outros jogadores dela, se você deixar ele ler o cliente do LoL.'} Se nada aparecer, desligue no LoL a opção do Modo Streamer que esconde o nome dos outros jogadores.</p><div class="linha" style="margin-top:12px">${S.client?'':'<button class="bt p" data-a="l-cli">Ligar a leitura do cliente</button>'}<button class="bt" data-a="l-diag">Copiar diagnóstico</button></div></div>`:''}
    <div class="lns">${RO.map(r=>{const l=j.lanes.find(x=>x.role===r);return`<div class="ln_">${jog(de(true,r),0,L.partial)}<div class="mei">${rot(r,22)}<span>${RT[r]}</span>${l&&l.n?`<b title="Já ajustado pela quantidade de jogos">${p1(l.wr)}</b><span>${L.unknown?'para o azul':'para o seu lado'}</span><small>${pl(l.n,'jogo','jogos')}</small>`:'<small>Sem jogos no seu elo</small>'}</div>${jog(de(false,r),1,L.partial)}</div>`}).join('')}</div>
    ${S.goal?`<p class="mg_"><small>Sua meta nesta partida</small><b>${esc(S.goal.text)}</b></p>`:''}
    ${eu?await kitDe(eu.champ,eu.role,Object.fromEntries(L.players.filter(p=>!p.ally).map(p=>[p.role,p.champ]))):''}
    <div class="duas"><div><h2>Para a sua rota</h2>${j.tips.map(t=>`<p class="nt_">${esc(t.text)}${cf(t.conf)}</p>`).join('')||'<p class="mute">Ainda sem partidas suficientes para uma dica confiável.</p>'}</div><div>${op?nota('vs:'+op.champ,`Sua nota contra ${esc(nm(op.champ))}`,'Ex.: respeitar o nível 2'):''}</div></div>`;
}

/* ---------- runas e build ---------- */
const sg=x=>(x>0?'+':x<0?'−':'')+num(Math.abs(x*100));
const itL=x=>`<div class="it_">${iti(x.id,40)}<span><b>${esc(D.items[x.id]?.name||x.id)}</b><small>${Math.round(x.pick*100)}% compram${x.min?`, aos ${int(x.min)}\u00a0min`:''}</small><small>${x.n<20?`Só ${pl(x.n,'jogo','jogos')}`:`<span class="${x.sure?x.diff>0?'v_':'d_':''}">${x.sure?`${sg(x.diff)} pontos de vitória`:'Na média'}</span> em ${int(x.n)}`}</small></span></div>`;
const itF=x=>`<div class="it_">${iti(x.id,40)}<span><b>${esc(D.items[x.id]?.name||x.id)}</b><small>${Math.round(x.pick*100)}% das partidas</small><small>Vence ${pc(x.w,x.n)} em ${int(x.n)}${cf(conf_(x))}</small></span></div>`;
const itP=x=>`<div class="it_">${iti(x.id,40)}<span><b>${esc(D.items[x.id]?.name||x.id)}</b><small>${pl(x.n,'partida','partidas')}, ${Math.round(x.pick*100)}%${x.min?`, aos ${int(x.min)}\u00a0min`:''}</small></span></div>`;
const ha=t=>{const h=(Date.now()-t)/36e5;return h<1?'agora há pouco':h<24?`há ${pl(Math.floor(h),'hora','horas')}`:h<24*30?`há ${pl(Math.floor(h/24),'dia','dias')}`:dm(t)};
const REG={KR:'Coreia',EUW1:'Europa',NA1:'América do Norte'};
function prosLinha(){
  const x=bres.prosSt;
  return`<p class="mute">${x.off?'A busca dos pros está desligada em Conta e ajustes.':x.loading?`Buscando as partidas dos pros${x.left?`: ${x.left===1?'falta 1':'faltam '+x.left}`:''}.`:x.error?esc(x.error):`Mostra o que eles escolhem, não o que mais vence: são poucas partidas.`} Lista de partidas do <button class="lk" data-a="l-lolvvv">lolvvv</button>, dados da Riot${x.at?`, atualizada ${ha(x.at)}`:''}.</p>`;
}
const quem=()=>`<h2>Quem jogou</h2><div class="qm">${bres.who.map(w=>{const [a,b]=w.runes?parR(w.runes):[];return`<div class="qm_" role="button" tabindex="0" data-a="l-placar" data-v="${esc(w.id)}" aria-label="Abrir a partida de ${esc(w.name)}"><div><b>${esc(w.name||'Pro')}</b><small>${REG[w.id.split('_')[0]]||''}, ${ha(w.when)}</small></div><span class="du">${pic(w.opp,34)}</span><div><b class="k">${w.k} / ${w.d} / ${w.a}</b><small class="${w.win?'v_':'d_'}">${w.win?'Vitória':'Derrota'}</small></div><span class="rr">${a?run(a,34):''}${b?run(b,20):''}</span><span class="bg_"><span>${fei(w.spells,24)}</span><span>${(w.buys.length?w.buys:w.items.filter(i=>D.items[i]?.final||D.items[i]?.boots)).slice(0,6).map(i=>iti(i,28)).join('')}</span></span></div>`}).join('')}</div>`;
async function build(){
  if(!C[B.champ])B.champ=D.champs[0].key;
  const k=B.champ+B.role;bres=await buildDe(B.champ,B.role,F.foes,src==='pros'&&mem.bk===k);await pegaHab(B.champ);
  if(mem.bk!==k){const era=src==='pros'&&mem.bk;mem.bk=k;pgR=0;src=era?'pros':bres.elo.n>=10||!bres.mine.n?'elo':'mine'}
  const s=bres[src],by={elo:bres.buy,mine:bres.myBuy,pros:bres.proBuy}[src],pk={elo:bres.pick,mine:bres.myPick,pros:bres.proPick}[src],pr=src==='pros',item=pr?itP:itL,ac=norm(bq)?acha(bq).slice(0,8):[],sd='<span class="mute">Sem dados</span>';
  const cab=`<div class="hero"><i class="arte" style="${art(B.champ,1)}"></i><div><h2>${esc(nm(B.champ))}</h2><div class="chips rts">${RO.map(r=>`<button data-a="l-brota" data-v="${r}" aria-pressed="${r===B.role}">${rot(r)}${RT[r]}</button>`).join('')}</div><div class="hbs">${habs(B.champ,44,by.skills?.[0]?.key||'')}</div></div><div class="tc"><input data-lo="bq" value="${esc(bq)}" placeholder="Trocar de campeão" autocomplete="off" spellcheck="false" aria-label="Trocar de campeão">${ac.length?`<div class="ac_">${ac.map((c,i)=>`<button data-a="l-champ" data-v="${c.key}" class="${i?'':'pri'}">${pic(c.key,30)}${esc(c.name)}</button>`).join('')}</div>`:''}</div></div>
    <div class="chips" style="margin:20px 0">${[['elo',`Seu elo (${pl(bres.elo.n,'jogo','jogos')})`],['mine',`Suas partidas (${int(bres.mine.n)})`],['pros',bres.prosSt.loading?'Pros (buscando)':`Pros (${int(bres.pros.n)})`]].map(([k,t])=>`<button data-a="l-src" data-v="${k}" aria-pressed="${k===src}">${t}</button>`).join('')}</div>${pr?prosLinha():''}`;
  if(pr&&!s.n)return cab+`<p class="mute" style="margin-top:12px">${bres.prosSt.loading||bres.prosSt.off||bres.prosSt.error?'':S.hasKey?bres.prosSt.n?'Os pros jogaram com ele em outra rota. Troque a rota aí em cima.':'Nenhuma partida recente de pro com ele.':'Conecte com a Riot para ver as partidas dos pros.'}</p>`;
  if(!s.n)return cab+`<p class="mute">${src==='elo'?S.hasKey?`Nenhuma partida de ${esc(nm(B.champ))} nesta rota apareceu na coleta ainda. Ela continua sozinha enquanto você não está jogando.`:'Conecte com a Riot para começar a juntar builds do seu elo.':'Você ainda não jogou com ele nesta rota.'}</p>`;
  if(pgR<0||pgR>=pk.groups.length)pgR=0;const tagp=x=>src==='elo'&&bres.proBuy.n>=5?x:0,rec={vence:'A que mais vence',pros:'Escolha dos pros',usada:'Recomendada'};
  return cab+`<p class="${s.n<30?'mute':''}" style="margin-bottom:6px">${pr?`<b class="gr_">${int(s.n)}</b> ${s.n===1?'partida':'partidas'} de pros nesta rota, ${pl(s.w,'vitória','vitórias')}.`:s.n<30?'Amostra pequena: use como ideia, não como regra.':`<b class="gr_">${p1(s.w/s.n)}</b> de vitória em ${pl(s.n,'jogo','jogos')}${cf(conf_(s))}`}</p>
  <div class="bd"><section><h2>Runas</h2><div class="pgs">${pk.groups.map((g,i)=>{const [a,b]=parR(g.key);return`<button data-a="l-pg" data-v="${i}" aria-pressed="${i===pgR}">${run(a,36)}${run(b,20)}<span><b>${esc(nomeR(g.key))}</b><small>${pr?`${g.n} de ${pl(s.n,'partida','partidas')}`:g.n?`${pc(g.w,g.n)} em ${pl(g.n,'jogo','jogos')}${cf(conf_(g))}`:'Sem jogos no seu elo'}${src==='elo'&&g.pro?`, pros: ${g.pro} de ${pk.proN}`:''}</small>${i?'':`<em>${src==='elo'?rec[pk.by]:'A mais usada'}</em>`}</span></button>`}).join('')}</div>${pk.groups.length?`${porque(pk,src)?`<p class="mute pqr">${porque(pk,src)}</p>`:''}${arvore(pk.groups[pgR].key,36)}`:''}
      <h2>Feitiços</h2><div class="gi">${s.spells.map(x=>`<div class="it_">${fei(x.key,36)}<span><b>${x.key.split(',').map(i=>FT[i]?.[1]||i).join(' e ')}</b><small>${pl(x.n,'jogo','jogos')}</small></span></div>`).join('')}</div></section>
    <section>${bres.notes.length||by.versus.length?`<h2>Contra este time</h2>${by.versus.length?`<div class="gi">${by.versus.map(x=>`<div class="it_">${iti(x.id,40)}<span><b>${esc(D.items[x.id]?.name)}</b><small>${Math.round(x.pick*100)}% compram contra ${esc(x.label)}</small><small>Nos outros jogos, ${Math.round(x.usual*100)}%</small></span></div>`).join('')}</div>`:''}${bres.notes.map(n=>`<p class="nt_">${esc(n)}</p>`).join('')}`:''}
      ${by.n>=5?`<h2>Ordem de compra</h2><div class="ods">${by.slots.map((v,i)=>`<div><h3>${i+1}º item</h3>${v.map(x=>item(x)+(tagp(bres.proBuy.slots[i]?.find(y=>y.id===x.id))?`<p class="prt">Pros: ${Math.round(bres.proBuy.slots[i].find(y=>y.id===x.id).pick*100)}%</p>`:'')).join('')||sd}</div>`).join('')}</div>
      <div class="ods"><div><h3>Botas</h3>${by.boots.map(item).join('')||sd}</div><div><h3>Começo</h3>${by.starts.map(x=>`<div class="it_">${x.key.split(',').map(i=>iti(+i,34)).join('')}<span><small>${Math.round(100*x.n/by.n)}%</small></span></div>`).join('')||sd}</div><div><h3>Ordem das habilidades</h3>${by.skills.map(x=>`<p class="so">${letras(x.key).map(l=>{const h=(hab[B.champ]||[]).find(y=>y.k===l);return h?ic(h.img,30,`h:${B.champ}:${l}`,'',h.nome):`<b>${l}</b>`}).join('<i></i>')}<small class="mute">${pl(x.n,'jogo','jogos')}</small></p>`).join('')||sd}</div></div>
      <p class="mute pe_">De ${pl(by.n,'partida','partidas')} com a compra minuto a minuto.${pr?'':' Cada item é comparado só com quem chegou ao mesmo ponto do jogo.'}</p>`:`<h2>Ordem de compra</h2><p class="mute">Aparece depois de 5 partidas com ele (${by.n} até agora).${pr?'':' A coleta dá prioridade aos campeões que você abre aqui.'}</p>`}
      ${pr?quem():''}
      ${s.supp.length?`<h2>Item de suporte</h2><div class="gi">${s.supp.map(itF).join('')}</div>`:''}
      ${pr?'':`<details ${by.n>=5?'':'open'}><summary>Itens no fim da partida</summary><p class="mute" style="margin:8px 0 12px">Aqui a vitória engana: quem está ganhando completa mais itens.</p><div class="gi">${[...s.boots,...s.items].map(itF).join('')||sd}</div></details>`}
      <p style="margin-top:22px"><button class="bt p" data-a="l-copia">Copiar conjunto para a loja</button></p><p class="mute" style="margin-top:8px">No cliente do LoL, abra Coleção, Itens, Importar conjunto, e cole.</p></section></div>`;
}
function conjunto(){
  const s=bres[src],by={elo:bres.buy,mine:bres.myBuy,pros:bres.proBuy}[src],b=[],p=(type,ids)=>{if(ids.length)b.push({type,items:ids.map(id=>({id:String(id),count:1}))})};
  p('Início',by.starts[0]?by.starts[0].key.split(',').map(Number):bres.start);p('Item de suporte',s.supp.map(x=>x.id));
  if(by.n>=5){by.slots.forEach((v,i)=>p(`${i+1}º item`,v.map(x=>x.id)));p('Botas',by.boots.map(x=>x.id));p('Contra este time',by.versus.map(x=>x.id))}else{p('Botas',s.boots.map(x=>x.id));p('Mais usados',s.items.map(x=>x.id))}
  return{title:`Tsuzuku ${nm(B.champ)} ${RT[B.role]}`,associatedMaps:[11],associatedChampions:[C[B.champ].id],blocks:b};
}

/* ---------- meus jogos ---------- */
const jc=new Map();
async function jogosDe(role,ranked){const k=JSON.stringify([role,ranked,S.riotId,S.games,S.eloGames/50|0,S.full]);if(!jc.has(k)){const v=await api(`matches?role=${role}&ranked=${ranked?1:0}`);jc.set(k,v);if(jc.size>6)jc.delete(jc.keys().next().value)}return jc.get(k)}
const sac=(m,s=30)=>(m.items||[]).filter(i=>D.items[i]).map(i=>iti(i,s)).join('');
const PT_=(x,y)=>[x/100,149-y/100];
/* t: escreve a hora de cada morte. cima: a sua base fica em cima, a direita (lado vermelho, como no minimapa) */
function fundoM(cima){
  const L=d=>`<path d="${d}" fill="none" stroke="var(--mute)" stroke-opacity=".5" stroke-width="1.5" stroke-linecap="round"/>`,T=(x,y,a,s)=>`<text x="${x}" y="${y}" text-anchor="${a}">${s}</text>`;
  return`<path d="M12 26 Q48 52 74 76 T124 124" fill="none" stroke="var(--rio)" stroke-width="13" stroke-linecap="round"/>${L('M14 116 L14 26 Q14 14 27 14 L116 14')}${L('M33 134 L122 134 Q135 134 135 121 L135 33')}${L('M36 113 L113 36')}${L('M5 109 A36 36 0 0 1 40 144')}${L('M109 5 A36 36 0 0 0 144 40')}<g fill="var(--mute)" font-size="6">${T(62,10,'middle','Top')}${T(62,143,'middle','Bot')}${T(88,72,'start','Mid')}${cima?T(144,17,'end','Sua base'):T(6,136,'start','Sua base')}</g>`;
}
function mapa(ds,hl,t,cima){
  const ps=ds.filter(d=>!hl||(hl==='early'?d.t<840:(d.why||[]).includes(hl))).map(d=>{const [x,y]=PT_(d.x,d.y);return{x,y,s:ms(d.t)}}),ro=t?rotulos(ps,cima):[];
  return`<svg class="map" viewBox="0 0 149 149" role="img" aria-label="Mapa com ${ds.length} mortes">${fundoM(cima)}
  ${ps.map((d,i)=>`<g stroke="var(--ruim)" stroke-width="1.6" stroke-linecap="round" opacity="${ds.length>60&&!hl?.6:.95}"><path d="M${d.x-2} ${d.y-2}l4 4m0-4l-4 4"/>${ro[i]?`${ro[i].f?`<path d="M${d.x} ${d.y}L${ro[i].f}" stroke="var(--mute)" stroke-width=".5"/>`:''}<text x="${ro[i].x}" y="${ro[i].y}" font-size="5.8" stroke="none" fill="var(--ink)">${d.s}</text>`:''}</g>`).join('')}</svg>`;
}
/* poe cada hora onde ela nao cobre outra: do lado, em cima, embaixo ou mais longe, com um fio ate a morte */
function rotulos(ps,cima){
  const H=5.4,feito=[{x:56,y:5,w:12,h:6},{x:56,y:138,w:12,h:6},{x:87,y:67,w:13,h:6},cima?{x:117,y:12,w:28,h:6}:{x:5,y:131,w:28,h:6}],bate=(a,b)=>Math.max(0,Math.min(a.x+a.w,b.x+b.w)-Math.max(a.x,b.x))*Math.max(0,Math.min(a.y+a.h,b.y+b.h)-Math.max(a.y,b.y)),xs=ps.map(p=>({x:p.x-2.6,y:p.y-2.6,w:5.2,h:5.2}));
  return ps.map(p=>{
    const w=p.s.length*3.15,c=[[3.6,-2.7],[-3.6-w,-2.7],[-w/2,-3.4-H],[-w/2,3.4]].map(([x,y])=>({x:p.x+x,y:p.y+y,w,h:H,k:0}));
    for(const d of [11,17,23,29])for(let a=0;a<12;a++){const x=p.x+Math.cos(a*Math.PI/6)*d,y=p.y+Math.sin(a*Math.PI/6)*d*.8;c.push({x:x-w/2,y:y-H/2,w,h:H,k:d/10,f:1})}
    let m=null;
    for(const [i,q] of c.entries()){const fora=q.x<1||q.y<1||q.x+w>148||q.y+H>148?99:0,s=fora+q.k+i*.01+feito.reduce((t,o)=>t+bate(q,o)*3,0)+xs.reduce((t,o)=>t+bate(q,o),0);if(!m||s<m.s)m={...q,s}}
    feito.push(m);
    const f=m.f?`${Math.max(m.x,Math.min(p.x,m.x+w)).toFixed(1)} ${(p.y>m.y+H?m.y+H:p.y<m.y?m.y:m.y+H/2).toFixed(1)}`:'';
    return{x:m.x.toFixed(1),y:(m.y+H-.9).toFixed(1),f};
  });
}
function marcas(lo,hi){if(hi-lo<1e-9){lo-=1;hi+=1}const w=(hi-lo)/2,p=10**Math.floor(Math.log10(w)),st=[1,2,2.5,5,10].map(x=>x*p).find(x=>x>=w)||10*p,a=Math.floor(lo/st)*st,o=[];for(let v=a;v<hi+st*.999;v+=st)o.push(+v.toFixed(6));return o}
function linha_(pts,f){
  const W=340,H=142,l=44,b=20,top=10,ok=pts.map((p,i)=>[p,i]).filter(x=>x[0].v!=null),vs=ok.map(x=>x[0].v),t=marcas(Math.min(...vs),Math.max(...vs)),lo=t[0],hi=t.at(-1),x=i=>l+8+i*(W-l-24)/Math.max(1,pts.length-1),y=v=>top+(H-b-top)*(1-(v-lo)/(hi-lo)),ca=Math.ceil(pts.length/4);
  return`<svg class="lnh" viewBox="0 0 ${W} ${H}" width="100%" role="img" aria-label="${esc(ok.map(([p])=>`${p.x}: ${f(p.v)}`).join('; '))}"><g font-size="11" fill="var(--mute)">${t.map(v=>`<line x1="${l}" x2="${W-8}" y1="${y(v)}" y2="${y(v)}" stroke="var(--line)"/><text x="${l-6}" y="${y(v)+4}" text-anchor="end">${f(v,1)}</text>`).join('')}${pts.map((p,i)=>(pts.length-1-i)%ca?'':`<text x="${x(i)}" y="${H-4}" text-anchor="middle">${p.x}</text>`).join('')}</g><polyline points="${ok.map(([p,i])=>`${x(i).toFixed(1)},${y(p.v).toFixed(1)}`).join(' ')}" fill="none" stroke="var(--acc)" stroke-width="2" stroke-linejoin="round"/>${ok.map(([p,i])=>`<circle cx="${x(i).toFixed(1)}" cy="${y(p.v).toFixed(1)}" r="4.2" fill="${p.fino?'var(--bg)':'var(--acc)'}" stroke="var(--acc)" stroke-width="2"><title>${esc(f(p.v))}, ${esc(p.sub)}</title></circle>`).join('')}</svg>`;
}
const pdlN=v=>{if(v>=2800)return`Mestre ${v-2800} PdL`;const d=Math.floor(v/100);return`${Object.values(ELO)[d>>2]} ${['IV','III','II','I'][d&3]}, ${v%100} PdL`},pdlC=v=>v>=2800?'Mestre':`${Object.values(ELO)[Math.floor(v/400)]?.slice(0,3)} ${['IV','III','II','I'][Math.floor(v/100)&3]}`;
const MED=[['deaths','Mortes por partida',1,'Mortes por partida',1],['csm','Farm por minuto',1,'Farm por minuto',0],['gold15','Ouro contra a rota aos 15 min',0,'Ouro contra a rota aos 15',0],['kp','Participação em abates',0,'Participação em abates',0],['err','Erros por partida',1,'',1]];
function evolui(g){
  const W=g.weeks||[],dd=new Map();for(const p of g.pdl||[])if(p.q==='RANKED_SOLO_5x5')dd.set(new Date(p.t).toDateString(),p);
  const ca=(t,c,s)=>`<figure><figcaption><b>${t}</b>${s||''}</figcaption>${c}</figure>`,un=k=>k==='kp'?'%':'';
  const cs=MED.map(([k,n,dc,r,menos])=>{if(W.filter(w=>w[k]!=null).length<2)return'';const t=g.analysis.trends.find(t=>t.label===r),f=v=>(k==='gold15'&&v>0?'+':'')+(k==='gold15'?int(v):num(v,dc))+un(k);let s='';
    if(t){const d=+t.now.toFixed(t.dec)- +t.prev.toFixed(t.dec);s=`<small class="${!d||!t.real?'':(d>0)!==!!menos?'v_':'d_'}">${!d?`${f(t.now)}, igual às ${g.analysis.trendN} anteriores`:`De ${f(t.prev)} para ${f(t.now)} nas últimas ${g.analysis.trendN}${t.real?'':', variação normal'}`}</small>`}
    return ca(n,linha_(W.map(w=>({x:dm(w.start),v:w[k],fino:w.n<3,sub:`semana de ${dm(w.start)}, ${pl(w.n,'partida','partidas')}`})),f),s)}).join('');
  const lp=[...dd.values()],lc=lp.length>1?ca('PdL na solo/duo',linha_(lp.slice(-30).map(p=>({x:dm(p.t),v:p.v,sub:`${dm(p.t)}, ${p.w} V ${p.l} D`})),(v,e)=>e?pdlC(v):pdlN(v)),`<small>${pdlN(lp.at(-1).v)}</small>`):'';
  return cs||lc?`<p class="mute" style="margin-bottom:18px">Cada ponto é uma semana. Ponto vazado tem menos de 3 partidas e diz pouco.</p><div class="evo">${lc}${cs}</div>`:'<p class="mute">Aparece quando houver partidas em pelo menos 2 semanas.</p>';
}
const lch=l=>`<tr><td>${pic(l.champ,30)}</td><td>${esc(nm(l.champ))}</td><td class="n">${l.w} V ${l.n-l.w} D</td><td class="n">${pc(l.w,l.n)}${cf(conf_(l))}</td></tr>`;
function aulasH(g){
  const A=g.aula||[];if(!A.length)return g.full<g.matches.length?`<p class="mute" style="margin-top:22px">Completando os dados das partidas antigas: ${g.full} de ${g.matches.length}. A aula da sua rota aparece aqui.</p>`:'';
  return A.map(a=>`<h2>Aula ${ROTA_[a.role]} nas suas partidas</h2><table class="cmp"><tr><th>Regra da aula do ${esc(a.who)}</th><th class="n">Cumpriu</th><th class="n">Vence quando cumpre</th><th class="n">Quando não</th></tr>${a.rules.map(x=>`<tr><td>${esc(x.title)}</td><td class="n">${x.ok} de ${x.n}</td><td class="n">${x.okWr==null?'<span class="mute">poucas</span>':Math.round(x.okWr*100)+'%'}</td><td class="n">${x.noWr==null?'<span class="mute">poucas</span>':Math.round(x.noWr*100)+'%'}</td></tr>`).join('')}</table>`).join('')+`<p class="mute pq_">A vitória só aparece com 5 partidas ou mais de cada lado, e poucas partidas ainda podem ser sorte.${g.full<g.matches.length?` Completando os dados das antigas: ${g.full} de ${g.matches.length}.`:''}</p>`;
}
function melhora(g){
  const a=g.analysis;
  return`${motivosH(g.matches)}<div class="duas"><div><h2>O que mais se repete nas derrotas</h2>${a.patterns.length?`<p class="mute">Só aparece o que dificilmente é coincidência. Clique para ver no mapa.</p>${a.patterns.slice(0,5).map(p=>`<button class="pat" data-a="l-quente" data-v="${p.id}" aria-pressed="${p.id===quente}"><b>${esc(p.title)}</b><span>${esc(p.tip)}</span>${p.withWr<0?`<small>Em ${p.games} das ${p.of} partidas em que você saiu na frente</small>`:`<span class="wb"><small>Acontece</small><i style="--v:${p.withWr*100}%;--c:var(--ruim)"></i><em>${Math.round(p.withWr*100)}%</em><small>Não</small><i style="--v:${p.withoutWr*100}%;--c:var(--bom)"></i><em>${Math.round(p.withoutWr*100)}%</em></span>`}</button>`).join('')}`:`<p class="mute">${a.n<10?'Ainda são poucas partidas para apontar um padrão com segurança.':'Nenhum erro se destaca nas derrotas com esse filtro.'}</p>`}</div>
    <div><h2>Onde você morre</h2>${mapa(a.deaths,['early','gank','alone','objective','bounty'].includes(quente)?quente:'')}<p class="mute" style="margin-top:8px">${pl(a.deaths.length,'morte','mortes')}. De lado vermelho o mapa é virado para a sua base ficar embaixo, e o top continua no top.</p></div></div>
  ${aulasH(g)}
  ${g.bench.length?`<h2>Onde dá para ganhar mais</h2><p class="mute">Sua média comparada com ${int(S.eloGames)} partidas do seu elo.</p><table><tr><th></th><th class="n">Você</th><th class="n">Quem joga assim vence</th><th class="n">Próxima faixa</th><th class="n">Quem chega lá vence</th></tr>${g.bench.slice(0,5).map(t=>`<tr><td>${rot(t.role)} ${RT[t.role]}: ${esc(t.label.toLowerCase())}</td><td class="n">${num(t.mine,t.dec)}</td><td class="n">${p1(t.wr)}</td><td class="n">${num(t.goalLo,t.dec)} a ${num(t.goalHi,t.dec)}</td><td class="n v_">${p1(t.goalWr)}${cf(t.conf)}</td></tr>`).join('')}</table>`:''}
  <div class="tres">${a.avgs.length?`<div><h2>Você e seus oponentes</h2><table><tr><th></th><th class="n">Você</th><th class="n">Eles</th></tr>${a.avgs.map(t=>`<tr><td>${esc(t.label)}</td><td class="n ${t.me>=t.opp?'v_':'d_'}">${num(t.me)}</td><td class="n">${num(t.opp)}</td></tr>`).join('')}</table></div>`:''}<div><h2>Seus campeões</h2><table>${a.champs.slice(0,8).map(lch).join('')}</table></div><div><h2>Oponentes difíceis</h2>${a.hard.length?`<table>${a.hard.slice(0,8).map(lch).join('')}</table>`:'<p class="mute">Nenhum oponente enfrentado 3 vezes ou mais está te vencendo.</p>'}</div></div>`;
}
async function games(){
  const lendo=S.syncDone<S.syncTotal?`<p class="mute" style="margin:14px 0">Lendo suas partidas: ${S.syncDone} de ${S.syncTotal}. A análise melhora enquanto isso.</p>`:'';
  gres=await jogosDe(G.role,G.ranked);const a=gres.analysis,M=gres.matches;
  const fl=`<div class="topo fl_"><div class="chips">${[['lista','Partidas'],['evolui','Evolução'],['melhora','O que melhorar'],['diario','Diário']].map(([k,t])=>`<button data-a="l-sub" data-v="${k}" aria-pressed="${k===sub}">${t}</button>`).join('')}</div><div class="linha"><select data-lo="grota" aria-label="Rota"><option value="">Todas as rotas</option>${RO.map(r=>`<option value="${r}" ${r===G.role?'selected':''}>${RT[r]}</option>`).join('')}</select><label class="ck"><input type="checkbox" data-lo="rank" ${G.ranked?'checked':''}>Só ranqueadas</label></div></div>`;
  if(!a.n)return(G.role||G.ranked?fl:'')+(lendo||`<p class="mute">${conn()?'Nenhuma partida com esse filtro.':'Conecte com a Riot para analisar suas partidas.'}</p>`);
  const t=M.reduce((q,m)=>[q[0]+m.k+m.a,q[1]+m.d],[0,0]),l=solo();
  const cab=`<div class="cab_">${S.goal?`<div class="mt"><small>Sua meta agora</small><b>${esc(S.goal.text)}</b><span class="linha"><span class="gd" role="img" aria-label="${S.goal.streak} de 3 seguidas">${[0,1,2].map(i=>`<i class="${i<S.goal.streak?'on':''}"></i>`).join('')}</span><button class="lk" data-a="l-meta">Trocar meta</button></span></div>`:''}<div><small>Últimas 20</small>${forma(M)}<span class="mute">${pc(M.slice(0,20).filter(x=>x.win).length,Math.min(20,M.length))} de vitória, ${num(t[0]/Math.max(1,t[1]))} de KDA</span></div>${l?`<div><small>Solo/duo</small><span class="eg">${elo(l.tier,52)}<b>${eloN(l)}</b></span></div>`:''}</div>`;
  const ln=m=>`<div class="pt_"><button data-a="l-abre" data-v="${esc(m.id)}" aria-label="Abrir ${esc(nm(m.champ))} contra ${esc(nm(m.opp))}"></button><span class="du">${pic(m.champ,54)}${pic(m.opp,26,'adv')}</span><div><b>${esc(nm(m.champ))}</b><span class="mute">contra ${esc(nm(m.opp))}, ${Math.round(m.dur/60)} min</span></div><div><div class="k">${m.k} / ${m.d} / ${m.a}</div><span class="${m.win?'v_':'d_'}">${m.win?'Vitória':'Derrota'}</span> <span class="mute">${dm(m.when)}</span></div><div class="bg_"><span>${fei(m.spells,26)}</span><span>${sac(m,30)}</span></div><span class="mute fg">${(m.flags||[]).slice(0,1).map(f=>esc(D.flags[f]?.Title||'')).join('')}</span><span class="bt" aria-hidden="true">Abrir</span></div>`;
  return pausaH()+cab+fl+lendo+(sub==='evolui'?evolui(gres):sub==='melhora'?melhora(gres):sub==='diario'?diario(gres):`<div class="pts_">${M.slice(0,most).map(ln).join('')}</div>${M.length>most?'<p style="margin-top:18px"><button class="bt" data-a="l-mais">Mostrar mais</button></p>':''}`);
}
const anota=async(k,v)=>{await api('note',{key:k,text:v});S.notes={...S.notes,[k]:v}};
/* o diario: um cartao por dia, com o que voce marcou, e o que as marcas mostram */
let dias=14,vdia=null;
function padroes(M){
  const mk=M.filter(m=>comoFoi(m.id));
  if(mk.length<5)return`<p class="mute">${mk.length?`Você marcou ${pl(mk.length,'partida','partidas')}. `:'Abra uma partida e diga como foi. '}Com 5 marcadas, os padrões começam a aparecer aqui.</p>`;
  const g=[...Object.entries(COMO).map(([k,t])=>[t,m=>comoFoi(m.id)===k]),...Object.entries(POR).map(([k,t])=>[t,m=>porque_(m.id).includes(k)])].map(([t,f])=>{const a=mk.filter(f),b=mk.filter(m=>!f(m)),w=l=>l.filter(m=>m.win).length;return{t,a:a.length,wa:w(a),b:b.length,wb:w(b)}}).filter(x=>x.a);
  return`<h2>O que suas marcas mostram</h2><table class="cmp"><tr><th>Quando você marca</th><th class="n">Partidas</th><th class="n">Vence</th><th class="n">Nas outras marcadas</th></tr>${g.map(x=>`<tr><td>${x.t}</td><td class="n">${x.a}</td><td class="n">${x.a>=5?`<b>${pc(x.wa,x.a)}</b>`:'<span class="mute">poucas</span>'}</td><td class="n">${x.a>=5&&x.b>=5?pc(x.wb,x.b):'<span class="mute">poucas</span>'}</td></tr>`).join('')}</table><p class="mute pq_">A vitória só aparece com 5 partidas ou mais. Com poucas, ainda pode ser sorte.</p>`;
}
function diario(g){
  if(!vdia){vdia={};call('lol_videos').then(v=>{for(const c of v.clipes)vdia[c.partida]=(vdia[c.partida]||0)+1;if(sub==='diario')render()}).catch(()=>{})}
  const D=new Map();for(const m of g.matches){const k=new Date(m.when).toDateString();D.has(k)?D.get(k).push(m):D.set(k,[m])}
  const P=(g.pdl||[]).filter(p=>p.q==='RANKED_SOLO_5x5').sort((a,b)=>a.t-b.t),L=[...D.entries()];
  const lp=k=>{const a=new Date(k),i=+a,f=i+864e5,no=P.filter(p=>p.t>=i&&p.t<f).at(-1),an=P.filter(p=>p.t<i).at(-1);return no&&an?no.v-an.v:null};
  return`${padroes(g.matches)}${L.slice(0,dias).map(([k,M])=>{const w=M.filter(m=>m.win).length,p=lp(k),c=M.reduce((t,m)=>t+(vdia[m.id]||0),0);
    return`<section class="djd"><h2>${new Date(k).toLocaleDateString('pt-BR',{weekday:'long',day:'numeric',month:'long'})}</h2><p class="linha">${w?`<b class="v_">${pl(w,'vitória','vitórias')}</b>`:''}${M.length>w?`<b class="d_">${pl(M.length-w,'derrota','derrotas')}</b>`:''}${p?`<span class="${cor(p)}">${sinal(p)} PdL</span>`:''}${c?`<span class="mute">${pl(c,'clipe','clipes')}</span>`:''}</p>${M.map(m=>{const q=comoFoi(m.id),n=S.notes?.['jogo:'+m.id];return`<div class="dl_"><button data-a="l-abre" data-v="${esc(m.id)}" aria-label="Abrir ${esc(nm(m.champ))} contra ${esc(nm(m.opp))}"></button>${pic(m.champ,40)}<div><b>${esc(nm(m.champ))}</b> <span class="mute">contra ${esc(nm(m.opp))}</span><div><span class="${m.win?'v_':'d_'}">${m.win?'Vitória':'Derrota'}</span>, ${m.k} / ${m.d} / ${m.a}${vdia[m.id]?`<span class="mute">, ${pl(vdia[m.id],'clipe','clipes')}</span>`:''}</div></div><div>${q?`<b>${COMO[q]}</b>${porque_(m.id).length?`<span class="mute">, ${porque_(m.id).map(x=>POR[x].toLowerCase()).join(', ')}</span>`:''}`:'<span class="mute">Sem marca</span>'}${n?`<p>${esc(n)}</p>`:''}</div></div>`}).join('')}</section>`}).join('')}${L.length>dias?'<p style="margin-top:18px"><button class="bt" data-a="l-dias">Mostrar mais dias</button></p>':''}`;
}
const capa_=(m,h)=>`<div class="hero dlgh"><i class="arte" style="${art(m.champ,1)}"></i><div><h2>${esc(nm(m.champ))} contra ${esc(nm(m.opp))}</h2><p><span class="${m.win?'v_':'d_'}">${m.win?'Vitória':'Derrota'}</span> em ${ms(m.dur)}, ${FILA[m.queue]||'Partida'}, ${m.k} / ${m.d} / ${m.a}, ${Math.round(m.kp*100)}% dos abates</p></div>${h||''}<button class="fechar" data-a="l-fechad" aria-label="Fechar">×</button></div>`;
/* uma partida sua: resumo, mortes, mapa, aula da rota e build. id abre; os dados chegam em seguida */
const partida=(id,ab)=>{const t={k:'meu',id,ab:ab||'resumo',min:null};pilha.length=0;empilha(t);return carrega(t)};
const resumo=id=>partida(id);
async function carrega(t){
  const viva=()=>pilha.includes(t)&&$('#dlg').open,ve=()=>{if(pilha.at(-1)===t)pinta()};
  try{t.j=await api('summary?id='+encodeURIComponent(t.id));ve()}catch(e){t.erro=String(e);return ve()}
  videos(t);
  const velho=!t.j.match.deep;
  /* start: quando o relogio comecou, para ligar os clipes. as lidas antes da 0.15 nao tem */
  if(velho||!t.j.match.deep.start){
    if(!velho&&!conn());else if(conn()){t.busca=velho;ve();try{await api('deep',{id:t.id});if(!viva())return;t.j=await api('summary?id='+encodeURIComponent(t.id));videos(t)}catch(e){if(velho)t.falta=String(e)}t.busca=0;ve()}
    else t.falta='Conecte com a Riot para ver o resumo completo desta partida.';
  }
  if(!viva())return;
  api('board?id='+encodeURIComponent(t.id)).then(b=>{t.b=b;ve()}).catch(()=>{});
  /* os PdL chegam um pouco depois */
  const m=t.j.match;
  if(t.j.summary.lp==null&&Date.now()-m.when<72e5&&FILA[m.queue])setTimeout(async()=>{if(!viva())return;try{t.j=await api('summary?id='+encodeURIComponent(t.id));ve()}catch{}},45000);
}
const GANHO={torre:['1 torre','torres'],placa:['1 placa','placas'],dragao:['o dragão','dragões'],anciao:['o Dragão Ancião','Dragões Anciões'],barao:['o Barão','Barões'],arauto:['o Arauto','Arautos'],larva:['1 larva','larvas'],inibidor:['1 inibidor','inibidores']};
const junta=l=>l.length>1?`${l.slice(0,-1).join(', ')} e ${l.at(-1)}`:l[0]||'',ganL=l=>(l||[]).map(g=>g.n>1?`${g.n} ${GANHO[g.what][1]}`:GANHO[g.what][0]),ganhos=l=>junta(ganL(l));
const LUGAR={bot:'no bot',mid:'no mid',top:'no top',rio:'no rio',nossa:'na sua selva',deles:'na selva deles',base:'na base','base deles':'na base deles'};
const sinal=(v,f=int)=>(v>0?'+':v<0?'−':'')+f(Math.abs(v)),cor=(v,z=0)=>v>z?'v_':v<-z?'d_':'';
const MOSTRA={'0':v=>int(Math.round(v)),'1':v=>num(v,1),'%':v=>Math.round(v*100)+'%',t:v=>ms(Math.round(v))};
function viradas(d){
  if(!d.swings.length)return'<p class="mute">Nenhuma virada grande: a diferença de ouro entre os times mudou aos poucos.</p>';
  const eu=s=>{const v=[s.k&&pl(s.k,'abate','abates'),s.ass&&pl(s.ass,'assistência','assistências'),s.d&&pl(s.d,'morte','mortes')].filter(Boolean);return v.length?junta(v):'fora das jogadas'};
  return`<div class="vir">${d.swings.map(s=>{const n=junta([s.kills&&pl(s.kills,'abate','abates'),...ganL(s.ours)].filter(Boolean)),o=junta([s.deaths&&pl(s.deaths,'abate','abates'),...ganL(s.theirs)].filter(Boolean));
    return`<div class="${s.gold>0?'bom':'ruim'}"><small>${s.a} a ${s.b} min</small><b>${sinal(s.gold)}</b><small>de ouro para o seu time</small><p>${n?`Seu time: ${n}.`:'Seu time não levou nada.'} ${o?`Eles: ${o}.`:'Eles não levaram nada.'}</p><p>Você: ${eu(s)}.</p></div>`}).join('')}</div>`;
}
function compara(j){
  const m=j.match,ba=(r,v)=>v==null||Math.abs(r.me-v)<=Math.abs(v)*.05?'':(r.me>v)!==r.lower?'v_':'d_';
  return`<table class="cmp"><tr><th></th><th class="n">Você</th><th class="n">${esc(nm(m.opp))}</th><th class="n">Sua média</th></tr>${j.rows.map(r=>{const f=MOSTRA[r.fmt];return`<tr><td>${esc(r.label)}</td><td class="n ${ba(r,r.opp)}"><b>${f(r.me)}</b></td><td class="n">${f(r.opp)}</td><td class="n mute">${r.avg==null?'':f(r.avg)}</td></tr>`}).join('')}</table><p class="mute pq_">${j.rowsN>=5?`Cor: você contra ${esc(nm(m.opp))}. A média é das suas ${j.rowsN} partidas anteriores nesta rota.`:'A sua média aparece quando houver 5 partidas anteriores completas nesta rota.'}</p>`;
}
function fases(d,m){
  const P=d.phases;if(!P.length)return'';
  const l=(t,f)=>`<tr><td>${t}</td>${P.map(p=>`<td class="n">${f(p)}</td>`).join('')}</tr>`,x=(a,b,f)=>`<b class="${cor(a-b,b*.05)}">${f(a)}</b> <span class="mute">${f(b)}</span>`,o=esc(nm(m.opp));
  return`<h2>Por fase</h2><table class="cmp"><tr><th></th>${P.map((p,i)=>`<th class="n">${i?`${p.a} a ${p.b} min`:`Até ${p.b} min`}</th>`).join('')}</tr>
    ${l(`Ouro contra ${o}`,p=>`<b class="${cor(p.gold,100)}">${sinal(p.gold)}</b>`)}${l(`XP contra ${o}`,p=>`<b class="${cor(p.xp,100)}">${sinal(p.xp)}</b>`)}${l('Ouro do time',p=>`<b class="${cor(p.team,300)}">${sinal(p.team)}</b>`)}
    ${m.role==='S'?'':l('Farm por minuto, você e ele',p=>x(p.cs,p.ocs,v=>num(v,1)))}${l('Dano por minuto, você e ele',p=>x(p.dmg,p.odmg,v=>int(Math.round(v))))}
    ${l('Abates, mortes e assistências',p=>`${p.k} / ${p.d} / ${p.ass}`)}${l('Abates do time com você',p=>p.kills?`${p.k+p.ass} de ${p.kills}`:'nenhum abate')}</table>`;
}
const MARCA={dragao:'Dragão',anciao:'Dragão Ancião',barao:'Barão',arauto:'Arauto',larva:'Larvas',torre:'Torre',inibidor:'Inibidor'},SIGLA={dragao:'D',anciao:'DA',barao:'B',arauto:'A',larva:'L',torre:'T',inibidor:'I'};
/* a partida inteira numa barra. o que tem video e botao */
function linhaT(d,m,v){
  const n=Math.max(1,(m.goldDiff||[]).length-1),X=t=>Math.min(100,Math.max(0,t/60/n*100)),x=t=>X(t).toFixed(2)+'%',eu=d.marks.filter(k=>['abate','assist','morte'].includes(k.k)),ob=d.marks.filter(k=>MARCA[k.k]);let ant=-9;
  const DIZ={abate:'você matou',assist:'você ajudou',morte:'você morreu'};
  const E=k=>{const f=k.k==='morte'&&videoM(v,k.t),t=`${ms(k.t)}: ${DIZ[k.k]}`;return f?`<button class="m_ morte" style="left:${x(k.t)}" data-a="l-ver" data-g="m" data-v="${esc(f.path)}" title="${t}. Assistir" aria-label="${t}. Assistir"></button>`:`<i class="m_ ${k.k}" style="left:${x(k.t)}" title="${t}"></i>`};
  const O=k=>{const p=Math.max(X(k.t),ant+2.05);ant=p;return`<i class="o_ ${k.us?'':'eles'}" style="left:${p.toFixed(2)}%" title="${ms(k.t)}: ${MARCA[k.k]}, ${k.us?'seu time':'eles'}">${SIGLA[k.k]}</i>`};
  const cs=(v?.clipes||[]).filter(c=>c.jt!=null);
  return`<div class="tlp"><span>Você</span><div>${eu.map(E).join('')}</div><span>Mapa</span><div>${ob.map(O).join('')}</div>${cs.length?`<span>Clipes</span><div>${cs.map(c=>`<button class="c_" style="left:${x(c.de??c.jt)};width:max(20px,${(X(c.ate??c.jt+20)-X(c.de??c.jt)).toFixed(2)}%)" data-a="l-ver" data-g="c" data-v="${esc(c.path)}" title="${esc(c.titulo||'Clipe')}" aria-label="Assistir ${esc(c.titulo||'clipe')}"></button>`).join('')}</div>`:''}</div>`;
}
function grafico(d,m,qual,v){
  const T=qual==='time',s1=T?d.team:m.goldDiff,s2=T?null:d.xp;if(!s1||s1.length<3)return'';
  const W=900,H=250,l=54,rt=14,t0=14,b=24,n=s1.length,all=[...s1,...(s2||[])],mx=Math.max(500,...all.map(Math.abs)),st=[500,1000,2000,2500,5000,10000].find(v=>mx/v<=2)||20000,top=Math.ceil(mx/st)*st,x=i=>l+i*(W-l-rt)/Math.max(1,n-1),y=v=>t0+(H-b-t0)*(1-(v+top)/(2*top)),gr=[];for(let v=-top;v<=top;v+=st)gr.push(v);
  const li=(s,c)=>`<polyline points="${s.map((v,i)=>`${x(i).toFixed(1)},${y(v).toFixed(1)}`).join(' ')}" fill="none" stroke="${c}" stroke-width="2.4" stroke-linejoin="round"/>`,xt=t=>x(Math.min(n-1,t/60)),o=esc(nm(m.opp)),obs=[...new Set(d.marks.filter(k=>MARCA[k.k]).map(k=>k.k))];
  return`<div class="topo" style="align-items:center"><h2>A partida inteira</h2><div class="chips">${[['rota',`Ouro e XP contra ${o}`],['time','Ouro dos times']].map(([k,t])=>`<button data-a="l-graf" data-v="${k}" aria-pressed="${(k==='time')===T}">${t}</button>`).join('')}</div></div>
  ${linhaT(d,m,v)}
  <svg class="gfc" viewBox="0 0 ${W} ${H}" width="100%" role="img" aria-label="${T?'Diferença de ouro entre os times':'Diferença de ouro e XP contra o oponente'} por minuto"><g font-size="12" fill="var(--mute)">${gr.map(v=>`<line x1="${l}" x2="${W-rt}" y1="${y(v)}" y2="${y(v)}" stroke="${v?'var(--line)':'var(--mute)'}"/><text x="${l-8}" y="${y(v)+4}" text-anchor="end">${sinal(v)}</text>`).join('')}${s1.map((_,i)=>i&&i%5===0?`<text x="${x(i)}" y="${H-5}" text-anchor="middle">${i} min</text>`:'').join('')}</g>
  ${d.quest&&!T?`<g><title>Missão de rota feita aos ${ms(d.quest.t)}${d.quest.exact?'':' (estimativa)'}</title><line x1="${xt(d.quest.t)}" x2="${xt(d.quest.t)}" y1="${t0}" y2="${H-b}" stroke="var(--ink)" stroke-opacity=".55" stroke-width="1.5" stroke-dasharray="4 4"/><text x="${xt(d.quest.t)+6}" y="${H-b-7}" font-size="12" fill="var(--ink)">missão</text></g>`:''}
  ${s2?li(s2,'var(--xp)'):''}${li(s1,'var(--acc)')}${s1.map((v,i)=>`<rect x="${x(i)-(W-l)/n/2}" y="${t0-8}" width="${(W-l)/n}" height="${H-b-t0+8}" fill="transparent"><title>${i} min: ${sinal(v)} de ouro${s2?`, ${sinal(s2[i])} de XP`:''}</title></rect>`).join('')}</svg>
  <p class="lgd mute">${T?'':`<span><i style="background:var(--acc)"></i>Ouro</span><span><i style="background:var(--xp)"></i>XP</span>`}<span><i class="m_ abate"></i>Abate</span><span><i class="m_ assist"></i>Assistência</span><span><i class="m_ morte"></i>Morte${v?.mortes.length?', clique para assistir':''}</span>${obs.map(k=>`<span><b>${SIGLA[k]}</b> ${MARCA[k]}</span>`).join('')}<span>Verde é do seu time</span></p>`;
}
const missao=d=>d.quest?`<p class="mute">${d.quest.exact?`Missão de rota feita aos <b>${ms(d.quest.t)}</b>.`:`Missão de rota feita por volta dos <b>${ms(d.quest.t)}</b>. É uma estimativa: a Riot não informou o momento, então o app somou os pontos pelas regras do jogo.`}</p>`:'';
/* o diario: como voce jogou, por que, e o que quiser escrever. fica junto das anotacoes */
const COMO={bem:'Joguei bem',normal:'Normal',mal:'Joguei mal'},POR={morri:'Morri demais',draft:'Draft',time:'Time',cansado:'Cansado'};
const comoFoi=id=>S.notes?.['como:'+id]||'',porque_=id=>(S.notes?.['por:'+id]||'').split(',').filter(x=>POR[x]);
function comoH(id){
  const c=comoFoi(id),p=porque_(id);
  return`<div class="como"><b>Como foi?</b><div class="chips">${Object.entries(COMO).map(([k,t])=>`<button data-a="l-como" data-v="${k}" aria-pressed="${c===k}">${t}</button>`).join('')}</div>${c?`<b>O que pesou?</b><div class="chips">${Object.entries(POR).map(([k,t])=>`<button data-a="l-por" data-v="${k}" aria-pressed="${p.includes(k)}">${t}</button>`).join('')}</div>`:''}${c||S.notes?.['jogo:'+id]?`<textarea data-lo="nota" data-k="${esc('jogo:'+id)}" aria-label="Sua anotação" placeholder="O que você faria diferente?">${esc(S.notes?.['jogo:'+id]||'')}</textarea>`:''}</div>`;
}
function resumoH({j,gf,vid}){
  const m=j.match,s=j.summary,d=m.deep,g=s.goal;
  return`${s.won?`<p class="cx"><b>Meta cumprida 3 vezes seguidas:</b> ${esc(s.won)}. A próxima está aqui embaixo.</p>`:''}
    ${comoH(m.id)}
    ${d?grafico(d,m,gf,vid)+missao(d):''}
    ${d?.zones.length?`<h2>${m.win?'O que decidiu a vitória':'O que decidiu a derrota'}</h2>${viradas(d)}`:''}
    <div class="bd inv"><section>${d?`<h2>Você e ${esc(nm(m.opp))}</h2>${compara(j)}`:''}</section>
    <section><h2>${s.faults.length?'O que rever':'Partida limpa'}</h2>${s.faults.length?s.faults.map(f=>`<div class="nt_"><b>${esc(f.title)}</b>${f.why?`<p>${esc(f.why)}</p>`:''}<p class="mute">${esc(f.tip)}</p></div>`).join(''):'<p class="mute">Nenhum dos erros que o app acompanha apareceu.</p>'}
      ${s.good.length?`<h2>O que foi bem</h2>${s.good.map(t=>`<p class="nt_ ok">${esc(t)}</p>`).join('')}`:''}${s.moments.length?`<h2>Contra ${esc(nm(m.opp))}</h2>${s.moments.map(t=>`<p class="nt_">${esc(t)}</p>`).join('')}`:''}</section></div>
    ${d?fases(d,m):''}${g?metaC(g):''}`;
}
/* os videos desta partida. a morte do video e a da Riot podem ter um ou dois segundos de diferenca */
const videoM=(v,t)=>v?.mortes.filter(x=>Math.abs(x.t-t)<=8).sort((a,b)=>Math.abs(a.t-t)-Math.abs(b.t-t))[0];
function videosM(t){
  const v=t.vid,l=v?.mortes||[];if(!v)return'';
  if(!l.length)return`<p class="mute">${v.liga?'Esta partida não tem vídeo das mortes. Eles são gravados nas partidas novas.':'Para rever suas mortes em vídeo, ligue <b>Gravar meus jogos</b> em Clipes.'}</p>`;
  if(t.apg)return`<div class="linha"><b>Mandar ${pl(l.length,'vídeo','vídeos')} desta partida para a Lixeira?</b><button class="bt p" data-a="l-mtira">Mandar</button><button class="bt" data-a="l-mapg">Cancelar</button></div>`;
  const g=l.every(x=>x.guarda);
  return`<div class="linha vm_">${l.length>1?`<button class="bt p" data-a="l-ver" data-g="m" data-v="${esc(l[0].path)}">Assistir todas</button>`:''}<button class="bt" data-a="l-mguarda" aria-pressed="${g}">${g?'Guardadas':'Guardar para sempre'}</button><button class="lk" data-a="l-mapg">Apagar</button></div><p class="mute pq_">${g?'A limpeza automática não mexe nestes vídeos.':`O app guarda as mortes das últimas ${v.n} partidas. As mais velhas vão para a Lixeira.`}</p>`;
}
/* o motivo de cada morte: a pessoa marca, o app so sugere o que os dados da Riot mostram */
const MOT={pos:'Posição',visao:'Sem visão',gan:'Ganância',flash:'Sem Flash',luta:'Luta ruim',nada:'Não tinha o que fazer'},MOTD={pos:'Fique atrás de quem inicia a luta e veja antes quem consegue te alcançar.',visao:'Sem saber onde está o caçador inimigo, segure a onda no seu lado do rio.',gan:'Depois do abate ou da torre, volte. Só siga se souber onde estão pelo menos 3 inimigos.',flash:'Sem Flash, jogue um passo mais atrás e deixe a onda lateral até ele voltar.',luta:'Antes de lutar, compare ouro, nível e quem do seu time chega a tempo.'};
const kMot=(id,t)=>`morte:${id}:${t}`,motivo=(id,t)=>{const v=S.notes?.[kMot(id,t)]||'';return MOT[v]?v:''};
function sugere(x,c){
  const w=x.why||[];
  if(w.includes('alone'))return['gan','você estava longe do time, no lado inimigo'];
  if(w.includes('gank'))return['visao','2 ou mais inimigos te pegaram na rota'];
  if(c&&x.n===1&&x.by&&(c.gap>=500||c.lvl>0))return['luta','quem te matou estava mais forte'];
  if(x.n>=3&&c&&!c.back)return['pos','3 ou mais te pegaram e seu time não respondeu'];
  return null;
}
function motH(id,x,c,visto){
  const m=motivo(id,x.t),s=m?null:sugere(x,c),bt=(k,on,su)=>`<button data-a="l-mot" data-t="${x.t}" data-v="${k}" aria-pressed="${on}" class="${su?'sug':''}">${MOT[k]}</button>`;
  return m?`<div class="chips mot"><small class="mute">Motivo</small>${bt(m,true)}<button class="lk" data-a="l-mot" data-t="${x.t}" data-v="${m}">Trocar</button></div>`
    :`<div class="chips mot ${visto?'visto':''}">${visto?'<b>Por que você morreu?</b>':'<small class="mute">Motivo</small>'}${Object.keys(MOT).map(k=>bt(k,false,s?.[0]===k)).join('')}${s?`<small class="mute">Sugestão: ${MOT[s[0]].toLowerCase()}, porque ${s[1]}.</small>`:''}</div>`;
}
/* soma as mortes marcadas; a tendencia compara so partidas em que todas foram marcadas */
function motivos(M){
  const n={},R=[];let tot=0;
  for(const m of M){const d=m.deaths||[],v=d.map(x=>motivo(m.id,x.t)).filter(Boolean);for(const k of v){n[k]=(n[k]||0)+1;tot++}if(d.length&&v.length===d.length)R.push(v)}
  const L=Object.entries(n).sort((a,b)=>b[1]-a[1]),top=L.find(x=>x[0]!=='nada'),k=Math.min(10,R.length>>1);let ten=null;
  if(top&&k>=3){const f=l=>l.reduce((t,v)=>t+v.filter(x=>x===top[0]).length,0)/k;ten={k,agora:f(R.slice(0,k)),antes:f(R.slice(k,2*k))}}
  return{L,tot,top,ten,feitas:R.length};
}
function motivosH(M){
  const x=motivos(M);if(x.tot<5)return`<h2>Por que você morre</h2><p class="mute">${x.tot?`Você marcou ${pl(x.tot,'morte','mortes')}. `:''}Abra uma partida, vá em Mortes e marque o motivo de cada uma. Com 5 marcadas, o que mais se repete aparece aqui.</p>`;
  const t=x.ten,dif=t&&t.agora-t.antes,mudou=t&&Math.abs(dif)>=.3&&Math.abs(dif)>=t.antes*.2;
  return`<h2>Por que você morre</h2><div class="pqm"><div>${x.top?`<b class="tt">${MOT[x.top[0]]}</b><p>É o erro que mais se repete: ${x.top[1]} de ${pl(x.tot,'morte marcada','mortes marcadas')}. ${MOTD[x.top[0]]}</p>`:'<p>Nas mortes que você marcou, não havia o que fazer.</p>'}
    ${t?`<p class="${mudou?dif<0?'v_':'d_':'mute'}">${mudou?dif<0?'Está diminuindo':'Está aumentando':'Sem mudança clara'}: ${num(t.agora,1)} por partida nas últimas ${t.k}, contra ${num(t.antes,1)} nas ${t.k} anteriores.</p>`:`<p class="mute">Para dizer se está diminuindo, o app precisa de 6 partidas com todas as mortes marcadas. Você tem ${x.feitas}.</p>`}</div>
    <div class="pqb">${x.L.map(([k,n])=>`<span>${MOT[k]}</span><i style="--v:${100*n/x.L[0][1]}%"></i><em>${n}</em>`).join('')}</div></div>`;
}
function mortesH({j,vid,apg,visto}){
  const m=j.match,d=m.deep,dz=m.deaths||[];
  if(!dz.length)return`<h2>Mortes</h2><p class="mute">${m.d?'A Riot não tem a linha do tempo desta partida.':'Você não morreu nesta partida.'}</p>`;
  const ln=(x,i)=>{const c=d?.deaths[i],q=esc(nm(x.by)),v=[];
    if(c&&x.by){const a=[c.gap>=300&&`${int(c.gap)} de ouro a mais`,c.gap<=-300&&`${int(-c.gap)} de ouro a menos`,c.lvl>0&&pl(c.lvl,'nível a mais','níveis a mais'),c.lvl<0&&pl(-c.lvl,'nível a menos','níveis a menos')].filter(Boolean);v.push(a.length?`${q} tinha ${junta(a)} que você`:`${q} estava igual a você em ouro e nível`)}
    const w=(x.why||[]).map(w=>PQ[w]);if(w.length)v.push(w.join('. '));
    if(c?.back)v.push(`Na mesma luta, seu time matou ${c.back}`);
    const dep=c?[c.lost.length?`eles levaram ${ganhos(c.lost)}`:'',c.gain.length?`seu time levou ${ganhos(c.gain)}`:''].filter(Boolean):[];
    return`<div><b>${ms(x.t)}</b>${x.by?pic(x.by,38):'<span class="ic cp" style="--s:38px"></span>'}<span>${x.by?`Para ${q}${x.n>1?` e mais ${x.n-1}`:', sozinho'}`:'Para torre, tropas ou monstro'}${c?`, ${LUGAR[c.zone]}`:''}${v.map(t=>`<small>${t}.</small>`).join('')}${c?`<small class="${c.lost.length?'d_':c.gain.length?'v_':''}">No minuto seguinte: ${dep.length?junta(dep):'nada mudou no mapa'}.</small>`:''}${motH(m.id,x,c,visto?.t===x.t)}</span>${(f=>f?`<button class="bt" data-a="l-ver" data-g="m" data-v="${esc(f.path)}" aria-label="Assistir a morte aos ${ms(x.t)}">Assistir</button>`:'')(videoM(vid,x.t))}</div>`};
  return`<div class="bd mt__"><section><h2>Onde você morreu</h2>${mapa(dz,'',1,!m.blue)}</section><section><h2>${pl(dz.length,'morte','mortes')}${d?.me.dead?`, ${ms(d.me.dead)} morto`:''}</h2>${videosM({vid,apg})}<div class="mrs">${dz.map(ln).join('')}</div></section></div>`;
}
/* os clipes desta partida, de qualquer programa */
const minV=new Map();
function clipesH({vid}){
  return`<h2>${pl(vid.clipes.length,'clipe','clipes')} desta partida</h2><div class="clips">${vid.clipes.map(c=>{const r=minV.get(c.path);return`<article class="clip"><div class="cx"><button class="cv" data-a="l-ver" data-g="c" data-v="${esc(c.path)}" aria-label="Assistir ${esc(c.titulo||'clipe')}"><span class="cm" data-mp="${esc(c.path)}">${r?.img?`<img src="${esc(r.img)}" alt="">`:''}</span></button></div><div class="ci"><div><b title="${esc(c.titulo||'')}">${esc(c.titulo||'Clipe')}</b><small class="mute">${esc({nvidia:'NVIDIA App',discord:'Discord',tsuzuku:'Tsuzuku'}[c.fonte]||'')}</small></div></div></article>`}).join('')}</div><p class="mute" style="margin-top:14px">Para cortar, renomear ou apagar, abra a aba Clipes do app.</p>`;
}
async function miniV(){
  for(const e of $$('#dlg [data-mp]')){const p=e.dataset.mp;if(minV.has(p))continue;minV.set(p,null);try{const r=await call('miniatura',{path:p});minV.set(p,r)}catch{}if(!$('#dlg').open)return;if(pilha.at(-1)?.ab==='clipes')pinta()}
}
async function videos(t){
  try{const v=await call('lol_videos'),de=x=>x.partida===t.id;t.vid={liga:v.liga,n:v.n,clipes:v.clipes.filter(de).sort((a,b)=>a.ts-b.ts),mortes:v.mortes.filter(de).sort((a,b)=>a.t-b.t)};if(pilha.at(-1)===t)pinta()}catch(e){console.warn('videos',e)}
}
/* o seu caminho: um ponto por minuto, com o minuto escolhido e os 3 anteriores em destaque */
function caminho(d,m,min){
  const p=d.path.map(q=>PT_(q[0],q[1])),i=Math.min(min,p.length-1),r=p.slice(Math.max(0,i-3),i+1);
  return`<svg class="map" viewBox="0 0 149 149" role="img" aria-label="Seu caminho no mapa, minuto ${i}">${fundoM(!m.blue)}${p.map((q,k)=>d.zones[k]?`<circle cx="${q[0]}" cy="${q[1]}" r="1.5" fill="var(--ink)" opacity="${k<=i?.55:.16}"><title>${k} min, ${LUGAR[d.zones[k]]}</title></circle>`:'').join('')}
    <polyline points="${r.map(q=>q.join(',')).join(' ')}" fill="none" stroke="var(--acc)" stroke-width="1.6" stroke-linejoin="round" stroke-dasharray="2.5 1.6"/><circle cx="${p[i][0]}" cy="${p[i][1]}" r="3.6" fill="${d.zones[i]?'var(--acc)':'var(--ruim)'}" stroke="var(--sup)" stroke-width="1"/></svg>`;
}
const doMin=(d,i)=>`<b>${i} min</b> ${d.zones[i]?`Você estava ${LUGAR[d.zones[i]]}.`:'Você estava morto.'}`;
function mapaH({j,min}){
  const m=j.match,d=m.deep,n=d.path.length-1,i=Math.min(min??Math.min(14,n),n),cz={},Z=['bot','mid','top','rio','nossa','deles','base','base deles'],F=d.phases;
  d.zones.forEach((z,k)=>{if(k&&z){const f=F.findIndex((p,q)=>k<p.b||q===F.length-1);(cz[z]??=F.map(()=>0))[f]++}});
  const tt=F.map((_,f)=>Math.max(1,Object.values(cz).reduce((t,v)=>t+v[f],0))),zs=Z.filter(z=>cz[z]);
  return`<div class="bd mt__"><section><h2>Seu caminho</h2><div id="cam">${caminho(d,m,i)}</div><input type="range" data-lo="min" min="0" max="${n}" value="${i}" aria-label="Minuto da partida" style="width:100%;max-width:420px;margin-top:10px"><p id="camt">${doMin(d,i)}</p><p class="mute">A Riot informa a posição uma vez por minuto. O que houve entre dois pontos não aparece.</p></section>
    <section><h2>Onde você passou o tempo</h2><table class="cmp"><tr><th></th>${F.map((p,k)=>`<th class="n">${k?`${p.a} a ${p.b} min`:`Até ${p.b} min`}</th>`).join('')}</tr>${zs.map(z=>`<tr><td>${LUGAR[z].replace(/^n[oa] /,x=>x==='no '?'No ':'Na ')}</td>${cz[z].map((v,f)=>`<td class="n" style="--p:${v/tt[f]}"><span class="ocp">${v?Math.round(100*v/tt[f])+'%':'0%'}</span></td>`).join('')}</tr>`).join('')}</table>
      <h2>Objetivos</h2>${d.objs.length?`<table class="cmp obj">${d.objs.map(o=>`<tr><td class="n"><b>${ms(o.t)}</b></td><td>${o.what==='larva'?pl(o.n,'larva','larvas'):MARCA[o.what]}</td><td class="${o.us?'v_':'d_'}">${o.us?'Seu time':'Eles'}</td><td class="mute">${o.part?'Você participou':!o.alive?'Você estava morto':o.near?'Você estava perto':`Vivo e longe, ${LUGAR[o.zone]}`}</td></tr>`).join('')}</table>`:'<p class="mute">Nenhum dragão, Arauto, larva ou Barão nesta partida.</p>'}</section></div>`;
}
const AULA_={ok:'Cumpriu',part:'Em parte',no:'Não cumpriu',na:'Sem dado'},ROTA_={B:'de ADC',S:'de suporte',M:'de mid'};
function aulaH({j}){
  const a=j.aula,v=a.rules.filter(x=>x.state!=='na'),ok=v.filter(x=>x.state==='ok').length;
  return`<h2>Aula ${ROTA_[j.match.role]}: ${ok} de ${v.length} cumpridas</h2><p class="mute">As regras vêm da aula do ${esc(a.who)}, conferidas com os dados desta partida.${j.match.role==='M'?' A aula é de 2023, então as dicas de itens ficaram de fora.':''}</p><div class="aul">${a.rules.map(x=>`<div class="${x.state}"><span>${AULA_[x.state]}</span><div><b>${esc(x.title)}</b><p>${esc(x.text)}</p></div></div>`).join('')}</div>`;
}
function buildH({j,b}){
  const m=j.match;
  return`<div class="bd"><section>${m.buys?.length?`<h2>Ordem dos itens</h2><div class="odi">${m.buys.map(b=>`<span>${iti(b.item,38)}<small>${ms(b.t)}</small></span>`).join('')}</div>`:''}<h2>Feitiços</h2><div class="tl_" style="margin-top:0">${fei(m.spells,38)}</div></section><section>${m.runes?`<h2>Suas runas</h2>${arvore(m.runes,30)}`:''}</section></div>${b?`<h2>Os dois times</h2>${times(b)}`:'<p class="mute">Buscando os dois times…</p>'}`;
}
function meuH(t){
  const j=t.j,fecha='<button class="fechar" data-a="l-fechad" aria-label="Fechar">×</button>';
  if(!j)return`<div class="lol pd plc"><div class="topo"><h2 role="status">${t.erro?esc(t.erro):'Abrindo a partida…'}</h2>${fecha}</div></div>`;
  const m=j.match,d=m.deep,s=j.summary,tem=!!d?.zones.length,A=[['resumo','Resumo'],['mortes','Mortes'],...(t.vid?.clipes.length?[['clipes','Clipes']]:[]),...(tem?[['mapa','Mapa e objetivos']]:[]),...(j.aula.rules.length?[['aula','Aula '+ROTA_[m.role]]]:[]),['build','Build e times']];
  if(!A.some(a=>a[0]===t.ab))t.ab='resumo';
  return`<div class="lol pd" data-sum="${esc(m.id)}">${capa_(m,s.lp==null?'':`<div class="big"><b class="${s.lp>=0?'v_':'d_'}">${s.lp>0?'+':s.lp<0?'−':''}${Math.abs(s.lp)}</b><span>PdL</span></div>`)}
    <div class="tl_">${[m.champ,...(m.allies||[])].map(c=>pic(c,38)).join('')}<span class="mute">contra</span>${(m.foes||[]).map(c=>pic(c,38)).join('')}<span class="its_">${sac(m,34)}</span></div>
    <div class="chips abp">${A.map(([k,n])=>`<button data-a="l-aba" data-v="${k}" aria-pressed="${k===t.ab}">${n}</button>`).join('')}</div>
    ${t.busca?'<p class="mute" role="status">Buscando o resumo completo desta partida…</p>':t.falta?`<p class="mute">${esc(t.falta)}</p>`:d&&!tem?'<p class="mute">A Riot não tem a linha do tempo desta partida, então faltam as fases, o mapa e a aula.</p>':''}
    ${({resumo:resumoH,mortes:mortesH,clipes:clipesH,mapa:mapaH,aula:aulaH,build:buildH})[t.ab](t)}</div>`;
}

/* ---------- historico de um jogador e placar ---------- */
/* telas uma por cima da outra no mesmo dialogo: partida, jogador, placar, outro jogador */
const pilha=[],MODO={0:'Personalizada',400:'Normal',420:'Solo/duo',430:'Normal',440:'Flex',450:'ARAM',480:'Rápida',490:'Rápida',700:'Clash',720:'ARAM Clash',900:'URF',1020:'Um por Todos',1300:'Nexus Blitz',1400:'Livro de Feitiços',1700:'Arena',1710:'Arena',1900:'URF',2300:'Brawl',2400:'ARAM: Desordem'};
let pT=0;
function pinta(nova){
  const t=pilha.at(-1);if(!t)return;
  const h=(pilha.length>1?'<div class="volta"><button class="bt" data-a="l-volta">Voltar</button></div>':'')+({meu:meuH,jog:jogH,placar:placarH})[t.k](t),dl=$('#dlg .dl');
  if(nova||!$('#dlg').open||!dl){abre(h);return}
  const x=document.createElement('template');x.innerHTML=h;casa(dl,x.content);
}
const logo=()=>{if(!pT)pT=setTimeout(()=>{pT=0;pinta()},120)};
function empilha(t){const a=pilha.at(-1);if(a)a.y=$('#dlg').scrollTop;pilha.push(t);pinta(true)}
function volta(){pilha.pop();pinta(true);$('#dlg').scrollTop=pilha.at(-1)?.y||0}
/* o aviso de fechou chega depois: se outra partida ja abriu, a pilha e dela */
$('#dlg').addEventListener('close',()=>{if(!$('#dlg').open)pilha.length=0});

function abreJog(id,name,champ){
  const t={k:'jog',id,name:name||'',champ,ranked:true,so:false,ids:[],rows:{},more:false,start:0,lg:null,err:'',carga:true};
  if(!$('#dlg').open)pilha.length=0;
  empilha(t);return maisJog(t);
}
const reJog=(t,x)=>{Object.assign(t,x,{ids:[],start:0,more:false,err:''});return maisJog(t)};
async function maisJog(t){
  t.carga=true;pinta();const v=t.v=(t.v||0)+1;
  try{
    const r=await api(`player?id=${encodeURIComponent(t.id)}&champ=${t.champ||''}&ranked=${t.ranked?1:0}&start=${t.start}`);
    if(t.v!==v)return;
    if(r.leagues){t.lg=r.leagues;t.mas=r.mastery}
    t.ids.push(...r.ids);t.start+=r.ids.length;t.more=r.more;
  }catch(e){if(t.v===v){t.err=String(e);t.carga=false;pinta()}return}
  return enche(t,v);
}
/* uma partida por vez, tres ao mesmo tempo; para se a pessoa fechar */
async function enche(t,v=t.v){
  t.carga=true;pinta();const f=t.ids.filter(i=>!t.rows[i]);
  await Promise.all([0,1,2].map(async()=>{while(f.length&&pilha.includes(t)&&t.v===v&&!t.err){
    const id=f.shift();try{const r=await api(`pgame?id=${encodeURIComponent(id)}&who=${encodeURIComponent(t.id)}`);t.rows[id]=r;if(r.name)t.name=r.name}catch(e){t.err=String(e)}logo()}}));
  if(t.v===v){t.carga=false;pinta()}
}
const linhaH=(r,w)=>`<div class="pt_ hs"><button data-a="l-placar" data-v="${esc(r.id)}" data-w="${esc(w)}" aria-label="Abrir ${esc(nm(r.champ))}${r.opp?' contra '+esc(nm(r.opp)):''}"></button><span class="du">${pic(r.champ,50)}${r.opp?pic(r.opp,24,'adv'):''}</span><div><b>${esc(nm(r.champ))}</b><span class="mute">${r.opp?'contra '+esc(nm(r.opp)):MODO[r.queue]||'Outro modo'}</span></div><div><div class="k">${r.k} / ${r.d} / ${r.a}</div>${r.remake?'<span class="mute">Refeita</span>':`<span class="${r.win?'v_':'d_'}">${r.win?'Vitória':'Derrota'}</span>`}</div><div class="bg_"><span>${fei(r.spells,24)}</span><span>${sac(r,28)}</span></div><span class="mute">${int(r.cs)} de farm<br>${Math.round(r.dur/60)} min</span><span class="mute">${ha(r.when)}<br>${MODO[r.queue]||'Outro modo'}</span></div>`;
function jogH(t){
  const todas=t.ids.map(i=>t.rows[i]).filter(r=>r&&!r.skip),v=todas.filter(r=>!t.so||r.champ===t.champ),ok=v.filter(r=>!r.remake),w=ok.filter(r=>r.win).length,falta=t.ids.filter(i=>!t.rows[i]).length;
  const l=(t.lg||[]).find(x=>x.queue==='RANKED_SOLO_5x5'),fx=(t.lg||[]).find(x=>x.queue==='RANKED_FLEX_SR'),[n,tag]=(t.name||'Jogador').split('#'),som=ok.reduce((a,r)=>[a[0]+r.k,a[1]+r.d,a[2]+r.a],[0,0,0]);
  let sq=0;for(const r of ok){if(r.win!==ok[0].win)break;sq++}
  const cs={},rs={};for(const r of ok){const c=cs[r.champ]??={n:0,w:0,k:0,d:0,a:0};c.n++;c.w+=r.win;c.k+=r.k;c.d+=r.d;c.a+=r.a;if(r.role)rs[r.role]=(rs[r.role]||0)+1}
  const kda=(k,d,a)=>d?num((k+a)/d):'Perfeito',el=x=>`${ELO[x.tier]||x.tier}${ALTO.includes(x.tier)?'':' '+x.rank}, ${x.lp} PdL`;
  return`<div class="lol pd"><div class="hero dlgh">${t.champ?`<i class="arte" style="${art(t.champ,1)}"></i>`:''}<div><h2>${esc(n)}${tag?`<small>#${esc(tag)}</small>`:''}</h2><p>${l?`${elo(l.tier,26)} ${el(l)}, ${pc(l.w,l.w+l.l)} em ${pl(l.w+l.l,'partida','partidas')}`:t.lg?'Sem elo na solo/duo':'Buscando o elo'}${fx?`<br>Flex: ${el(fx)}`:''}${t.mas&&t.champ?`<br>${kk(t.mas)} de maestria com ${esc(nm(t.champ))}`:''}</p></div><button class="fechar" data-a="l-fechad" aria-label="Fechar">×</button></div>
    <div class="topo fl_"><div class="chips"><button data-a="l-hrank" aria-pressed="${t.ranked}">Só ranqueadas</button>${t.champ?`<button data-a="l-hso" aria-pressed="${t.so}">Só de ${esc(nm(t.champ))}</button>`:''}</div>${t.carga&&!t.err?`<span class="mute" role="status">${t.ids.length?falta===1?'Falta 1 partida':`Faltam ${falta} partidas`:'Buscando as partidas'}</span>`:''}</div>
    ${ok.length?`<div class="rj"><div><small>${t.so?`Com ${esc(nm(t.champ))}`:`Últimas ${ok.length}`}</small>${forma(ok)}<span>${pl(w,'vitória','vitórias')} em ${ok.length}, ${pc(w,ok.length)}</span></div><div><small>KDA médio</small><b>${kda(...som)}</b><span>${som.map(x=>num(x/ok.length)).join(' / ')}</span></div><div><small>Sequência</small><b class="${ok[0].win?'v_':'d_'}">${sq}</b><span>${ok[0].win?sq===1?'vitória':'vitórias seguidas':sq===1?'derrota':'derrotas seguidas'}</span></div>${Object.keys(rs).length?`<div><small>Rotas</small><span class="rts_">${Object.entries(rs).sort((a,b)=>b[1]-a[1]).slice(0,3).map(([r,x])=>`<span title="${RT[r]}">${rot(r,24)}${Math.round(100*x/ok.length)}%</span>`).join('')}</span></div>`:''}</div>
    ${t.so?'':`<div class="cj_">${Object.entries(cs).sort((a,b)=>b[1].n-a[1].n||b[1].w-a[1].w).slice(0,6).map(([c,x])=>`<div>${pic(c,38)}<span><b>${esc(nm(c))}</b><small>${pc(x.w,x.n)} em ${pl(x.n,'jogo','jogos')}</small><small>${x.d?kda(x.k,x.d,x.a)+' de KDA':'KDA perfeito'}</small></span></div>`).join('')}</div>`}`:''}
    <div class="pts_">${v.map(r=>linhaH(r,t.id)).join('')}</div>
    ${t.err?`<p class="cx">${esc(t.err)} <button class="lk" data-a="l-hde">Tentar de novo</button></p>`:!t.carga&&!v.length?`<p class="mute">${t.so?`Nenhuma partida de ${esc(nm(t.champ))} entre as ${todas.length} carregadas.`:'Nenhuma partida para mostrar.'}</p>`:''}
    ${t.more&&!t.carga&&!t.err?'<p style="margin-top:18px"><button class="bt" data-a="l-hmais">Mostrar mais</button></p>':''}</div>`;
}
async function abrePlacar(id,quem){
  const t={k:'placar',id,quem,b:null,err:''};if(!$('#dlg').open)pilha.length=0;empilha(t);
  try{t.b=await api('board?id='+encodeURIComponent(id))}catch(e){t.err=String(e)}if(pilha.at(-1)===t)pinta();
}
function times(b,quem){
  const mx=Math.max(1,...b.teams.flatMap(t=>t.players.map(p=>p.dmg))),o='TJMBS';
  return b.teams.map(t=>`<div class="tm"><h3><span class="${t.win?'v_':'d_'}">${t.win?'Vitória':'Derrota'}</span> ${t.id===100?'Time azul':t.id===200?'Time vermelho':''}<small>${pl(t.k,'abate','abates')}, ${kk(t.gold)} de ouro</small></h3>${[...t.players].sort((x,y)=>o.indexOf(x.role)-o.indexOf(y.role)).map(p=>{const [a]=p.runes?parR(p.runes):[],ab=b.open&&p.id;return`<div class="tp ${p.me||p.id===quem?'eu':''}"${ab?` role="button" tabindex="0" data-a="l-jog" data-id="${esc(p.id)}" data-n="${esc(p.name)}" data-v="${p.champ}" aria-label="Ver o histórico de ${esc(p.name.split('#')[0]||nm(p.champ))}"`:''}>${pic(p.champ,40)}<span class="fs">${fei(p.spells,18)}${a?run(a,20):''}</span><div><b>${esc(p.name.split('#')[0]||nm(p.champ))}</b><small>${p.me?'Você, ':''}${esc(nm(p.champ))}</small></div><b class="k">${p.k} / ${p.d} / ${p.a}</b><span class="mute">${int(p.cs)}<small>farm</small></span><span class="dn"><i style="--v:${100*p.dmg/mx}%"></i><small>${kk(p.dmg)} de dano</small></span><span class="mute">${kk(p.gold)}<small>ouro</small></span><span class="its">${sac(p,26)}</span></div>`}).join('')}</div>`).join('');
}
function placarH(t){
  const b=t.b;return`<div class="lol pd plc"><div class="topo"><div><h2 style="margin:0">${b?`${MODO[b.queue]||'Partida'}, ${ms(b.dur)}`:'Partida'}</h2><p class="mute">${b?`${ha(b.when)}${b.open?'. Clique em um jogador para ver o histórico dele.':''}`:t.err?esc(t.err):'Abrindo a partida.'}</p></div><button class="fechar" data-a="l-fechad" aria-label="Fechar">×</button></div>${b?times(b,t.quem):''}</div>`;
}
document.addEventListener('keydown',e=>{const t=e.target;if((e.key==='Enter'||e.key===' ')&&t.matches?.('.lol [role=button][data-a]')){e.preventDefault();t.click()}});

/* ---------- conta e ajustes ---------- */
const ESTI={'':'Qualquer coisa',h:'Hypercarry',p:'Proteger o time',e:'Iniciar luta',t:'Tanque',d:'Mergulhar e matar rápido',k:'Dano de longe',s:'Pressionar a lateral'};
const op=(k,t,d,on)=>`<div class="op"><div><label for="l-${k}"><b>${t}</b></label><p>${d}</p></div><input type="checkbox" id="l-${k}" data-lo="liga" data-k="${k}" ${on?'checked':''}></div>`;
async function cfg(){
  const M=S.model||{},st=S.styles||{};
  return`<div class="aj la"><h2>${conn()?'Conta da Riot':'Conecte sua conta para começar'}</h2>
  ${conn()?'':'<p class="mute" style="margin-bottom:14px">Abra o portal da Riot, entre com a sua conta e copie a chave. A de desenvolvimento vence em 24 horas; a pessoal, que você pede registrando o Tsuzuku, não vence.</p>'}
  <form id="l-conta" class="fc"><label>Chave da Riot<input name="k" type="password" autocomplete="off" placeholder="${S.hasKey?`Chave salva, termina em ${esc(S.keyEnd)}. Cole outra para trocar`:'RGAPI-...'}"></label><label>Seu Riot ID<input name="rid" value="${esc(S.riotId)}" placeholder="Nome#TAG" spellcheck="false"></label><label>Servidor<select name="pf">${Object.entries(SERV).map(([k,v])=>`<option value="${k}" ${k===S.platform?'selected':''}>${v}</option>`).join('')}</select></label>
    <div class="linha"><button class="bt p">Salvar</button><button type="button" class="bt" data-a="l-detecta">Usar a conta aberta no LoL</button><button type="button" class="lk" data-a="l-portal">Abrir o portal da Riot</button>${S.hasKey?'<button type="button" class="lk" data-a="l-esquece">Apagar a chave</button>':''}</div></form>
  <p class="mute" style="margin-top:12px">A chave fica cifrada pelo Windows neste PC e só é enviada à própria Riot.</p>
  <h2>Automático</h2>
  ${op('noLive','Reconhecer a partida','Lê uma vez os campeões, rotas, feitiços e nicks que a tela de carregamento já mostra.',!S.noLive)}
  ${op('client','Ler o cliente do LoL',`Preenche o draft sozinho e descobre qual conta está logada. A Riot não dá suporte oficial a essa leitura, então pode parar em qualquer atualização.${S.client?S.clientSt==='on'?' Cliente encontrado agora.':' O cliente não está aberto agora.':''}`,S.client)}
  ${op('noNotify','Mostrar avisos','Quando a partida for reconhecida e quando o resumo ficar pronto.',!S.noNotify)}
  ${op('noPause','Sugerir uma pausa','Depois da partida, quando você perde 2 seguidas ou perde de madrugada e os seus números mostram que isso pesa. Nunca aparece durante o jogo.',!S.noPause)}
  ${op('noPros','Buscar as partidas dos pros','Lê uma página do lolvvv por campeão que você abre, no máximo uma vez por dia. Os dados de cada partida vêm da Riot.',!S.noPros)}
  <h2>Partidas do seu elo</h2><p class="mute">${int(S.eloGames)} partidas ranqueadas guardadas dos dois últimos patches. É delas que saem as runas, as builds e o draft. A coleta para enquanto você joga.</p>
  ${op('collect','Coletar partidas','Anda sozinha com o Tsuzuku aberto ou na bandeja, dentro do limite da sua chave.',S.collect)}
  <div class="els">${Object.keys(ELO).slice(0,7).map(k=>`<label><input type="checkbox" data-lo="elo" value="${k}" ${S.tiers.includes(k)?'checked':''}>${elo(k,26)}${ELO[k]}</label>`).join('')}</div>
  <h2>Seu estilo por rota</h2><p class="mute" style="margin-bottom:12px">Só ajuda a ordenar as opções do draft.</p><div class="ests">${RO.map(r=>`<label>${rot(r,22)}<span>${RT[r]}</span><select data-lo="estilo" data-k="${r}">${Object.entries(ESTI).map(([k,t])=>`<option value="${k}" ${(st[r]||'')===k?'selected':''}>${t}</option>`).join('')}<optgroup label="Um campeão principal">${D.champs.map(c=>`<option value="champ:${c.key}" ${st[r]==='champ:'+c.key?'selected':''}>${esc(c.name)}</option>`).join('')}</optgroup></select></label>`).join('')}</div>
  <h2>O que pesa no draft</h2>${M.testN?`<p class="mute">${M.learned?`Testado em ${int(M.testN)} partidas do seu elo, sempre fora do aprendizado: olhando só o draft, acerta o vencedor em ${p1(M.acc)}, e varia de ${p1(M.accLo)} a ${p1(M.accHi)} conforme as partidas do teste. Na sorte seria 50%: o jogo decide quase tudo.`:`Testado em ${int(M.testN)} partidas e o draft ainda não ajudou a prever o vencedor, então a composição não está pontuando.`}${M.oldN?` Inclui ${int(M.oldN)} partidas de patches anteriores, que melhoraram o acerto.`:''}</p><table class="ps">${M.factors.map((f,i)=>{const x=v=>(v>0?'+':v<0?'−':'')+num(Math.abs(v));return`<tr><td>${esc(f.label)}</td><td class="n">${f.state==='pesa'?i<3?'<b>Pesa</b><small>varia por campeão</small>':`<b class="${f.effect>0?'v_':'d_'}">Pesa ${x(f.effect)} pontos</b><small>entre ${x(f.lo)} e ${x(f.hi)}</small>`:f.state==='pouco'?`<b>Quase não muda</b><small>no máximo ${num(Math.max(Math.abs(f.lo),Math.abs(f.hi)))} pontos</small>`:i<3?'<b>Em dúvida</b><small>precisa de mais partidas</small>':f.share<.05?`<b>Poucos casos</b><small>aparece em ${num(f.share*100)}% das partidas</small>`:`<b>Em dúvida</b><small>entre ${x(f.lo)} e ${x(f.hi)} pontos</small>`}</td></tr>`}).join('')}</table>`:`<p class="mute">Com 1.500 partidas do elo, o app mede quanto cada fator pesa e testa o próprio acerto (${int(M.games||S.eloGames)} até agora).</p>`}
  <h2>Regras da Riot</h2><p class="mute">Esta aba só lê: não escolhe, não bane, não aceita fila e não troca runas por você. Não mexe no jogo nem olha a memória dele, não tem nada por cima da tela e não acompanha tempos, ouro ou posições durante a partida. Quem joga com o nome oculto continua oculto. Os ícones vêm da Riot; os de rota e de elo, do CommunityDragon. Dados do patch ${esc(S.version)}. O Tsuzuku não é um produto da Riot Games nem tem o apoio dela.</p></div>`;
}

/* ---------- leitura de print ---------- */
let ocrW=null,lendo=false;
async function ocr(){
  if(!window.Tesseract)await new Promise((ok,no)=>{const s=document.createElement('script');s.src='ocr/tesseract.min.js';s.onload=ok;s.onerror=()=>no('Não consegui abrir o leitor de texto.');document.head.append(s)});
  const b=new URL('ocr',location.href).href;ocrW||=Tesseract.createWorker('por',1,{workerPath:b+'/worker.min.js',corePath:b+'/tesseract-core-simd-lstm.wasm.js',langPath:b,workerBlobURL:false,cacheMethod:'none',gzip:true});return ocrW;
}
async function textos(bmp,c){
  const w=await ocr();await w.setParameters({tessedit_pageseg_mode:'6'});
  const le=async(x0,x1)=>{const o=[];for(let i=0;i<5;i++){
    const cv=document.createElement('canvas'),sx=c.x+x0*c.w,sw=(x1-x0)*c.w,sy=c.y+(.105+.0634*i-.0175)*c.w,sh=.035*c.w,k=Math.max(1,96/sh);cv.width=sw*k;cv.height=sh*k;
    const g=cv.getContext('2d',{willReadFrequently:true});g.imageSmoothingQuality='high';g.drawImage(bmp,sx,sy,sw,sh,0,0,cv.width,cv.height);
    const d=g.getImageData(0,0,cv.width,cv.height),a=d.data;let lo=255,hi=0;const L=new Uint8Array(a.length/4);
    for(let p=0;p<L.length;p++){const v=Math.max(a[p*4],a[p*4+1],a[p*4+2]);L[p]=v;if(v<lo)lo=v;if(v>hi)hi=v}
    if(hi-lo<40){o.push([]);continue}
    for(let p=0;p<L.length;p++)a[p*4]=a[p*4+1]=a[p*4+2]=255-255*(L[p]-lo)/(hi-lo);
    g.putImageData(d,0,0);o.push((await w.recognize(cv)).data.text.split('\n').map(s=>s.trim()).filter(Boolean).slice(0,4))}
    return o};
  return{ally:await le(.0935,.235),foe:await le(.765,.934)};
}
async function lePrint(blob){
  if(lendo||!D)return;lendo=true;aviso('Lendo o print.');
  try{
    tb='draft';esc_=false;q='';const j=await call('lol_print',new Uint8Array(await blob.arrayBuffer())),bmp=await createImageBitmap(blob);let erro;linhas=null;
    for(const c of[j,...(j.alt||[])])if(!linhas||linhas.proof<8&&!linhas.sure){ // cada posicao possivel da janela precisa se confirmar
      let tx={ally:[],foe:[]};try{tx=await textos(bmp,c.client)}catch(e){console.warn(e)}
      try{const g=await api('rows',{allies:c.allies,foes:c.foes,allyText:tx.ally,foeText:tx.foe,sure:c.sure,whole:c.whole});if(!linhas||g.proof>linhas.proof){linhas=g;j.bans=c.bans}}catch(e){erro=e}}
    if(!linhas)throw erro;
    F.allies=linhas.allies;F.foes=linhas.foes;if(j.bans?.length)F.bans=j.bans.filter(k=>![...Object.values(F.allies),...Object.values(F.foes)].includes(k));
    if(linhas.me>=0)poeRota(linhas.rowRoles[linhas.me]);sel=['foes',F.role];foco='';
    const n=Object.keys(F.allies).length+Object.keys(F.foes).length;await render();
    aviso(`Li ${pl(n,'campeão','campeões')}${F.bans.length?` e ${pl(F.bans.length,'banimento','banimentos')}`:''}${linhas.me>=0?`. Sua rota: ${RT[F.role].toLowerCase()}`:''}. Confira antes de usar.`);
  }finally{lendo=false}
}
document.addEventListener('paste',e=>{if(pag!=='lol'||$('#dlg').open||$('#dlg2').open)return;const f=[...e.clipboardData?.items||[]].find(x=>x.type.startsWith('image/'))?.getAsFile();if(f){e.preventDefault();tenta(()=>lePrint(f))}});

/* ---------- cliques ---------- */
const copia=async(t,ok)=>{try{await navigator.clipboard.writeText(t)}catch{const a=document.createElement('textarea');a.value=t;document.body.append(a);a.select();const f=document.execCommand('copy');a.remove();if(!f)throw'O Windows não deixou copiar. Tente de novo.'}aviso(ok)};
const salva=async(c,ok)=>{await api('config',c);S=await api('state');await render();if(ok)aviso(ok)};
const D_=f=>b=>{f(b.dataset.v,b);return render()};
Object.assign(A,{
  'l-tab':b=>quero(b.dataset.v),
  'l-vaga':async b=>{const [t,r]=b.dataset.v.split(':'),ig=sel[0]===t&&sel[1]===r;esc_=!(ig&&esc_);sel=[t,r];q='';await render();if(esc_)$('[data-lo=q]').focus({preventScroll:true})},
  'l-poe':D_(poe),'l-todos':D_(()=>{todos=!todos}),'l-tira':D_(()=>{delete F[sel[0]][sel[1]];esc_=false}),'l-fecha':D_(()=>{esc_=false;q='';if(sel[0]==='bans')sel=['foes',F.role]}),
  'l-rota':D_(r=>{poeRota(r);foco=''}),'l-desban':D_(k=>{F.bans=F.bans.filter(x=>x!==k)}),'l-meu':D_(k=>{F.allies[F.role]=k;foco=k}),
  'l-foco':async b=>{foco=b.dataset.v;await render();$('.st')?.scrollIntoView({block:'nearest'})},
  'l-banir':async()=>{const on=sel[0]==='bans'&&esc_;sel=on?['foes',F.role]:['bans',''];esc_=!on;q='';await render();if(!on)$('[data-lo=q]').focus()},
  'l-limpa':D_(()=>{F.allies={};F.foes={};F.bans=[];linhas=null;esc_=false;foco='';sel=['foes',F.role]}),
  'l-sou':D_(i=>{poeRota(linhas.rowRoles[i]);linhas.me=+i}),
  'l-build':b=>{B={champ:b.dataset.v,role:b.dataset.r||F.role};if(tb==='live'&&lv?.live)F.foes=Object.fromEntries(lv.live.players.filter(p=>!p.ally).map(p=>[p.role,p.champ]));return quero('build')},
  'l-print':async()=>{try{for(const i of await navigator.clipboard.read()){const t=i.types.find(t=>t.startsWith('image/'));if(t)return lePrint(await i.getType(t))}}catch{throw'Aperte Ctrl+V para colar o print aqui.'}throw'Não há print copiado. Na janela do LoL, aperte Alt+PrtSc e volte aqui.'},
  'l-brota':D_(r=>{B.role=r}),'l-champ':D_(k=>{B.champ=k;bq='';const p=C[k].pos;if(p&&!p.includes(B.role))B.role=p[0]}),'l-src':D_(v=>{src=v;pgR=0}),'l-pg':D_(v=>{pgR=+v}),'l-lolvvv':()=>call('open_url',{url:`https://www.lolvvv.com/champion/${C[B.champ].alias}/probuilds`}),
  'l-jog':b=>abreJog(b.dataset.id,b.dataset.n,b.dataset.v),'l-placar':b=>abrePlacar(b.dataset.v,b.dataset.w),'l-volta':volta,
  'l-hmais':()=>{const t=pilha.at(-1);return maisJog(t)},'l-hrank':()=>{const t=pilha.at(-1);return reJog(t,{ranked:!t.ranked})},'l-hso':()=>{const t=pilha.at(-1);t.so=!t.so;pinta()},'l-hde':()=>{const t=pilha.at(-1);t.err='';return enche(t)},
  'l-copia':()=>copia(JSON.stringify(conjunto()),'Conjunto copiado.'),
  'l-sub':D_(v=>{sub=v;vdia=null}),'l-quente':D_(v=>{quente=quente===v?'':v}),'l-mais':D_(()=>{most+=40}),'l-dias':D_(()=>{dias+=14}),
  'l-meta':async()=>{S.goal=(await api('goal',{next:true})).goal;await render();aviso('Meta trocada.')},
  'l-abre':b=>partida(b.dataset.v),'l-aba':b=>{const t=pilha.at(-1);t.ab=b.dataset.v;t.apg=0;pinta(true);if(t.ab==='clipes')miniV()},
  'l-mot':async b=>{const t=pilha.at(-1),id=t.j.match.id,k=b.dataset.t,v=b.dataset.v;await anota(kMot(id,k),motivo(id,k)===v?'':v);if(t.visto?.t===+k)t.visto=null;pinta()},
  'l-npausa':async()=>{guarda('pausa',S.pausa.id);await render()},
  'l-ver':b=>{const t=pilha.at(-1),m=t.j.match;if(b.dataset.g==='m'&&t.ab==='mortes'){t.visto=(m.deaths||[]).find(x=>videoM(t.vid,x.t)?.path===b.dataset.v&&!motivo(m.id,x.t));pinta()}const l=b.dataset.g==='c'?t.vid.clipes:t.vid.mortes;return call('assistir',{path:b.dataset.v,lista:l.map(x=>x.path),nomes:l.map(x=>x.titulo||`Morte aos ${ms(Math.round(x.t))}`),titulo:`${nm(m.champ)} contra ${nm(m.opp)}`})},
  'l-mguarda':async()=>{const t=pilha.at(-1),l=t.vid.mortes,sim=!l.every(x=>x.guarda);await call('morte_guarda',{paths:l.map(x=>x.path),sim});l.forEach(x=>x.guarda=sim);pinta()},
  'l-mapg':()=>{const t=pilha.at(-1);t.apg=!t.apg;pinta()},
  'l-mtira':async()=>{const t=pilha.at(-1);t.apg=0;const n=await call('morte_tira',{paths:t.vid.mortes.map(x=>x.path)});aviso(`${pl(n,'vídeo foi','vídeos foram')} para a Lixeira.`);await videos(t)},
  'l-como':async b=>{const t=pilha.at(-1),k='como:'+t.id,v=S.notes?.[k]===b.dataset.v?'':b.dataset.v;await anota(k,v);if(!v)await anota('por:'+t.id,'');pinta()},
  'l-por':async b=>{const t=pilha.at(-1),p=porque_(t.id),v=b.dataset.v;await anota('por:'+t.id,(p.includes(v)?p.filter(x=>x!==v):[...p,v]).join(','));pinta()},'l-graf':b=>{pilha.at(-1).gf=b.dataset.v;pinta()},
  'l-fechad':()=>$('#dlg').close(),
  'l-confere':async()=>{await api('live/now',{});aviso('Conferindo com a Riot.');setTimeout(()=>{if(pag==='lol'&&tb==='live')tenta(render)},1800)},
  'l-cli':async()=>{await salva({client:true});await api('live/now',{});aviso('Ligado. Procurando a partida.')},
  'l-diag':()=>copia(`Tsuzuku, patch ${S.version}, servidor ${S.platform}\nleitura do cliente: ${S.client?S.clientSt:'desligada'}\njogadores com nome no jogo: ${lv.live.players.filter(p=>!p.hidden).length} de 10\n${(lv.log||[]).join('\n')}`,'Diagnóstico copiado. Ele não tem nomes nem a sua chave.'),
  'l-portal':()=>api('portal',{}),
  'l-detecta':async()=>{const x=await api('detect',{});S=await api('state');await render();aviso('Conta encontrada: '+x.riotId)},
  'l-esquece':()=>salva({forgetKey:true},'Chave apagada.'),
});
document.addEventListener('submit',e=>{if(e.target.id!=='l-conta')return;const t=e.target;tenta(async()=>{const c={riotId:t.rid.value,platform:t.pf.value},k=t.k.value.trim();if(k)c.key=k;const era=conn();t.k.value='';document.activeElement?.blur();await salva(c,'Salvo.');if(!era&&conn())await quero('games')})});
document.addEventListener('input',e=>{const k=e.target.dataset.lo;if(k==='q'){q=e.target.value;tenta(render)}else if(k==='bq'){bq=e.target.value;tenta(render)}else if(k==='min'){const t=pilha.at(-1),d=t?.j?.match.deep;if(d){t.min=+e.target.value;$('#cam').innerHTML=caminho(d,t.j.match,t.min);$('#camt').innerHTML=doMin(d,t.min)}}});
document.addEventListener('keydown',e=>{
  const k=e.target.dataset?.lo;
  if(pag==='lol'&&e.ctrlKey&&!e.altKey&&!e.shiftKey&&e.key.toLowerCase()==='f'){const c=$('[data-lo=q],[data-lo=bq]');if(c&&!$('#dlg').open){e.preventDefault();c.focus();c.select()}}
  if(k!=='q'&&k!=='bq')return;
  if(e.key==='Enter'){e.preventDefault();const c=norm(e.target.value)&&acha(e.target.value)[0];if(!c)return;tenta(async()=>{if(k==='q'){poe(c.key);await render();$('[data-lo=q]').focus()}else await A['l-champ']({dataset:{v:c.key}})})}
  else if(e.key==='Escape'){e.preventDefault();q=bq='';esc_=false;tenta(render)}
});
document.addEventListener('change',e=>{const t=e.target,k=t.dataset.lo;if(!k)return;tenta(async()=>{
  if(k==='nota'){const x=t.dataset.k;await api('note',{key:x,text:t.value});S.notes={...S.notes,[x]:t.value};t.defaultValue=t.value;aviso('Nota salva.')}
  else if(k==='grota'){G.role=t.value;quente='';most=20;await render()}else if(k==='rank'){G.ranked=t.checked;most=20;await render()}
  else if(k==='liga'){const n=t.dataset.k;await salva({[n]:/^no/.test(n)?!t.checked:t.checked,...(n==='collect'?{tiers:S.tiers}:{})},t.checked?'Ligado.':'Desligado.')}
  else if(k==='elo'){const v=$$('[data-lo=elo]').filter(x=>x.checked).map(x=>x.value);if(!v.length){t.checked=true;throw'Deixe pelo menos um elo.'}await salva({tiers:v,collect:S.collect})}
  else if(k==='estilo')await salva({styles:{...S.styles,[t.dataset.k]:t.value}},'Estilo salvo.');
})});

/* ---------- acompanha o motor so com a aba aberta ---------- */
let vT=0,vJ='',selR='',selI=0,selF='',liveI=null,olho_=null,ult=0;
const olhando=()=>{const o=pag==='lol'&&!document.hidden&&document.hasFocus();if(o!==olho_){olho_=o;call('lol_olha',{on:o}).catch(()=>{})}};
addEventListener('focus',()=>{olhando();if(vT&&pag==='lol'){clearTimeout(vT);vT=setTimeout(passo,50)}});addEventListener('blur',olhando);
function selecao(){ // o que o cliente mostra entra no draft sozinho
  const x=S.sel,k=x?x.id+':'+x.rev:'';if(!D||!x||k===selR)return false;
  const pri=x.id!==selI;selR=k;selI=x.id;linhas=null;if(pri){selF='';esc_=false;q=''}
  F.allies={...x.allies};F.foes={...x.foes};F.bans=[...x.bans];if(x.role&&x.role!==F.role){foco='';poeRota(x.role)}
  if(x.mine&&!x.locked)foco=x.mine;else if(x.locked&&selF!==x.mine){selF=foco=x.mine;B={champ:x.mine,role:F.role}}
  if(pri){tb='draft';aviso(x.role?`Seleção reconhecida. Sua rota: ${RT[x.role].toLowerCase()}.`:'Seleção reconhecida.')}
  return pri||tb==='draft';
}
async function passo(){
  vT=0;olhando();if(pag!=='lol')return;
  /* partida rolando e a janela fora da frente: so os dados dos jogadores, e bem de vez em quando */
  if(parada()&&tb!=='live'){vigia();return}
  if(!document.hidden)try{
    const s=await api('state'),t=JSON.stringify(s),mudou=t!==vJ;vJ=t;S=s;let re=mudou;
    if(selecao())re=true;
    if(D&&liveI!==S.liveId){if(liveI!==null&&S.liveId){tb='live';aviso('Sua partida começou.')}liveI=S.liveId;re=true}
    const quer=S.nav||(S.fresh&&!S.liveId&&!S.sel?'resumo:'+S.fresh:'');
    if(D&&quer&&!$('#dlg').open){await api('seen',{});S.nav=S.fresh='';if(quer.startsWith('resumo:')){tb='games';await render();await resumo(quer.slice(7))}}
    if(tb==='live'&&(S.liveId||Date.now()-ult>15000)){const l=await api('live');if(JSON.stringify(l)!==JSON.stringify(lv)){lv=l;re=true}ult=Date.now()}
    /* escrevendo em um campo, a tela espera */
    const a=document.activeElement,escreve=a?.matches?.('main textarea,main select,main #l-conta input');
    if(re&&!escreve&&pag==='lol'&&(!(S.syncDone<S.syncTotal)||Date.now()-ult2>4000||!D)){ult2=Date.now();await render()}
  }catch(e){console.warn(e)}
  vigia();
}
let ult2=0;
function vigia(){olhando();if(!vT&&pag==='lol')vT=setTimeout(passo,parada()?10000:!D?500:S.sel?900:S.syncDone<S.syncTotal||S.liveId?2000:3000)}
/* veio de um aviso do Windows: "lol/live", "lol/resumo:ID" */
window.lolVai=async a=>{const x=a.slice(4);await base();if(x.startsWith('resumo:')){await quero('games');await api('seen',{}).catch(()=>{});await resumo(x.slice(7))}else await quero(x in TB?x:'live')};
/* a busca geral procura nas suas partidas pelo campeao, pelo oponente ou por "vitoria" e "derrota" */
window.lolAcha=async t=>{
  const ps=t.split(/\s+/).map(norm).filter(Boolean);if(!ps.length||ps.join('').length<2||!await call('lol_ligado'))return[];
  await base();if(!D||!S.games)return[];if(pag!=='lol')S=await api('state');
  const M=(await jogosDe('',false)).matches,tx=m=>[nm(m.champ),nm(m.opp),m.win?'vitoria':'derrota','lol league of legends partida'].map(x=>x.split(' ').map(norm).join(' ')+' '+norm(x)).join(' ').split(' ');
  return M.filter(m=>{const w=tx(m);return ps.every(p=>w.some(x=>x.startsWith(p)))}).sort((a,b)=>b.when-a.when).map(m=>({id:m.id,when:m.when,titulo:`${nm(m.champ)} contra ${nm(m.opp)}`,texto:`${m.win?'Vitória':'Derrota'}, ${m.k} / ${m.d} / ${m.a}`,img:($('img',Object.assign(document.createElement('div'),{innerHTML:pic(m.champ,44)}))||{}).src}));
};
/* o resumo que os visuais mostram em Hoje: elo, meta e as ultimas 20 */
window.lolHoje=async()=>{
  if(!await call('lol_ligado'))return null;
  await base();if(pag!=='lol')S=await api('state');if(!conn())return null;const l=solo();
  const M=D&&S.games?(await jogosDe('',false)).matches.slice(0,20).reverse():[];
  return{elo:l?eloN(l):'',pdl:l?l.lp:null,meta:S.goal?.text||'',f:M.map(m=>({w:!!m.win,d:m.d}))};
};
window.LOL_={ocr,get S(){return S},get D(){return D},get F(){return F},lePrint,get tb(){return tb},gres:()=>gres,partida};
})();
