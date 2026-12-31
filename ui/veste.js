'use strict';
/* as outras janelas usam as cores e as letras do visual escolhido */
const VCOR={cinema:'#ff5347,#1a0b12',vitrine:'#ffd98f,#2a1408',rpg:'#ffe15a,#14103a',ceu:'#ffd3a0,#221a48',comando:'#ff8c1a,#0a0602',manga:'#e4002b,#fff',blocos:'#5e5cf7,#fff',neon:'#ff5a4d,#1c0605',estante:'#f0b53c,#2a1a10',caderno:'#ffd23f,#1d2333'};
/* o overlay fica em cima do jogo e do vídeo: nos visuais claros ele usa cores escuras */
const VESC={manga:'#0b0b0c,#0b0b0c,#1d1d20,#38383d,#4a4a50,#fff,#c6c6cb,#e4002b,#fff',blocos:'#16151f,#16151f,#242230,#35324a,#4c4866,#fff,#c4c0d8,#8f8dff,#111114',caderno:'#26314b,#26314b,#33415f,#46577d,#5d6f98,#fff,#d3dbee,#ffd23f,#1d2333',estante:'#1d3c34,#1d3c34,#26493f,#336457,#477c6d,#fff3de,#d3dfce,#f0b53c,#2a1a10'},VCH=['bg','side','sup','sup2','line','ink','mute','acc','acc-ink'];
function veste(c,letras,escuro){
  const h=document.documentElement,v=VCOR[c.visual]?c.visual:'';let l=document.querySelector('#vcss');
  if((l?.dataset.v||'')!==v){l?.remove();if(v){l=document.createElement('link');l.id='vcss';l.rel='stylesheet';l.dataset.v=v;l.href=`v/${v}.css`;document.head.append(l)}}
  if(letras){if(v){const[a,b]=VCOR[v].split(',');h.style.setProperty('--acc',a);h.style.setProperty('--acc-ink',b)}return}
  document.body.style.fontSize=v==='caderno'?'18px':'';
  const e=escuro&&VESC[v];if(v&&!e)h.dataset.v=v;else delete h.dataset.v;
  h.dataset.tema=e?'':v?['manga','blocos','caderno'].includes(v)?'papel':'':c.tema==='img'?'':c.tema||'';
  VCH.forEach((k,n)=>e?h.style.setProperty('--'+k,e.split(',')[n]):h.style.removeProperty('--'+k));
  if(c.cores&&!v)try{const o=JSON.parse(c.cores);for(const k in o)if(k!=='claro')h.style.setProperty('--'+k,o[k])}catch{}
}
