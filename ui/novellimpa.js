'use strict';
/* Do livro so entra texto e imagem. O EPUB e uma pagina da web: script, estilo, formulario, quadro e endereco de fora ficam do lado de la.
   Usado no PC e no celular. `img(endereco)` diz de onde vem cada imagem; `null` tira ela. */
const LIMPA_OK={p:'p',div:'div',section:'div',article:'div',aside:'aside',header:'div',footer:'div',main:'div',figure:'figure',figcaption:'figcaption',h1:'h2',h2:'h2',h3:'h3',h4:'h3',h5:'h3',h6:'h3',br:'br',hr:'hr',em:'em',i:'em',cite:'em',b:'strong',strong:'strong',u:'u',s:'s',del:'s',sub:'sub',sup:'sup',small:'small',blockquote:'blockquote',ul:'ul',ol:'ol',li:'li',dl:'div',dt:'strong',dd:'p',table:'table',thead:'thead',tbody:'tbody',tr:'tr',td:'td',th:'th',pre:'pre',code:'code',ruby:'ruby',rt:'rt',rp:'rp',center:'div'};
function limpaHtml(t,img){
  /* o xhtml fecha marca vazia com "/>", e o navegador le isso como marca aberta */
  const d=new DOMParser().parseFromString(t.replace(/<\?xml[^>]*\?>/,'').replace(/<(script|style|title|a|p|div|span|i|b|em|strong|td|iframe|textarea)\b([^<>]*)\/>/gi,'<$1$2></$1>'),'text/html'),o=document.createDocumentFragment();
  const anda=(de,para)=>{for(const n of de.childNodes){
    if(n.nodeType===3){para.append(n.data);continue}if(n.nodeType!==1)continue;
    const k=n.localName.toLowerCase(),id=n.getAttribute('id')||(k==='a'&&n.getAttribute('name'));
    if(/^(script|style|link|meta|title|head|iframe|object|embed|form|input|button|select|textarea|template|noscript|audio|video|canvas|math)$/.test(k))continue;
    let e=null;
    if(k==='img'||k==='image'){const u=img(n.getAttribute('src')||n.getAttribute('href')||n.getAttribute('xlink:href')||'');if(u){e=document.createElement('img');e.src=u;e.alt=n.getAttribute('alt')||'';e.loading='lazy'}}
    else if(k==='a'&&n.hasAttribute('href')&&!/^[a-z][a-z0-9+.-]*:|^\/\//i.test(n.getAttribute('href').trim())){e=document.createElement('a');e.href='#';e.dataset.h=n.getAttribute('href').trim()}
    else if(LIMPA_OK[k])e=document.createElement(LIMPA_OK[k]);
    else if(id&&k!=='svg'&&k!=='body')e=document.createElement('span');
    if(e){if(id)e.dataset.id=id;if(/center/.test((n.getAttribute('align')||'')+(n.getAttribute('style')||'')))e.className='meio';if(k==='td'||k==='th')for(const c of['colspan','rowspan']){const v=+n.getAttribute(c);if(v>1&&v<50)e.setAttribute(c,v)}para.append(e)}
    anda(n,e||para);
  }};
  anda(d.body,o);
  /* paragrafo vazio so abre buraco no texto */
  for(const p of o.querySelectorAll('p,div'))if(!p.textContent.trim()&&!p.querySelector('img,hr,[data-id]')&&!p.dataset.id)p.remove();
  return o;
}
function limpaTxt(t){
  const o=document.createDocumentFragment(),l=t.split('\n');
  /* arquivo com linha quebrada no meio da frase: junta ate a linha em branco */
  const ch=l.filter(x=>x.trim()),vaz=l.length-ch.length,med=ch.map(x=>x.length).sort((a,b)=>a-b)[ch.length>>1]||0,junta=vaz>3&&ch.length>vaz*1.6&&med>50&&med<95;
  let b=[];const poe=()=>{if(b.length){const p=document.createElement('p');p.textContent=b.join(' ');o.append(p);b=[]}};
  for(const x of l){const s=x.trim();if(!s){poe();continue}if(/^([*\-_=~#•◇◆☆★]\s*){3,}$/.test(s)){poe();o.append(document.createElement('hr'));continue}b.push(s);if(!junta)poe()}
  poe();return o;
}
