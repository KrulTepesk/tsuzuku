'use strict';
/* as outras janelas usam as cores e as letras do visual escolhido */
const VCOR={cinema:'#ff5347,#1a0b12',vitrine:'#ffd98f,#2a1408',rpg:'#ffe15a,#14103a',ceu:'#ffd3a0,#221a48',comando:'#ff8c1a,#0a0602',manga:'#e4002b,#fff',blocos:'#5e5cf7,#fff',neon:'#ff5a4d,#1c0605',estante:'#f0b53c,#2a1a10',caderno:'#ffd23f,#1d2333'};
function veste(c,letras){
  const h=document.documentElement,v=VCOR[c.visual]?c.visual:'';let l=document.querySelector('#vcss');
  if((l?.dataset.v||'')!==v){l?.remove();if(v){l=document.createElement('link');l.id='vcss';l.rel='stylesheet';l.dataset.v=v;l.href=`v/${v}.css`;document.head.append(l)}}
  if(letras){if(v){const[a,b]=VCOR[v].split(',');h.style.setProperty('--acc',a);h.style.setProperty('--acc-ink',b)}return}
  if(v)h.dataset.v=v;else delete h.dataset.v;
  h.dataset.tema=v?['manga','blocos','caderno'].includes(v)?'papel':'':c.tema==='img'?'':c.tema||'';
  for(const k of['bg','side','sup','sup2','line','ink','mute','acc','acc-ink'])h.style.removeProperty('--'+k);
  if(c.cores&&!v)try{const o=JSON.parse(c.cores);for(const k in o)if(k!=='claro')h.style.setProperty('--'+k,o[k])}catch{}
}
