# MangaDex de verdade: busca, ficha, leitor e capitulo marcado sozinho.
import base64,io
import os,sys,time,subprocess,shutil,json,psutil
from playwright.sync_api import sync_playwright
T=os.environ.get('RUNNER_TEMP',os.environ.get('TEMP','/tmp'));W=os.path.join(T,'lol-dados');A=os.path.join(T,'LastPick');AV=os.path.join(os.environ.get('TEMP','/tmp'),'lol-ao-vivo')
os.makedirs('prints',exist_ok=True)
for d in(W,A):shutil.rmtree(d,ignore_errors=True)
if os.path.exists(AV):os.remove(AV)
env=dict(os.environ,TG_AUTOTESTE=os.path.join(T,'a.json'),TG_DIR=W,TG_LASTPICK=A,TG_LOL_BASE='http://127.0.0.1:9931',WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9333')
for h in('HKLM','HKCU'):subprocess.run(['reg','add',h+r'\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments','/v','Tsuzuku.exe','/t','REG_SZ','/d','--remote-debugging-port=9333','/f'],check=True,capture_output=True)
def abre():
    p=subprocess.Popen(['./Tsuzuku.exe'],env=env)
    u=None
    for _ in range(60):
        try:
            b=pw.chromium.connect_over_cdp('http://127.0.0.1:9333');pg=[x for c in b.contexts for x in c.pages if 'index.html' in x.url or x.url.rstrip('/').endswith('tauri.localhost')]
            if pg:break
            u=[x.url for c in b.contexts for x in c.pages]
        except Exception as e:u=str(e)
        time.sleep(1)
    else:
        import urllib.request
        try:print('json',urllib.request.urlopen('http://127.0.0.1:9333/json',timeout=5).read()[:800])
        except Exception as e:print('sem porta',e)
        for q in psutil.process_iter(['name','cmdline']):
            if q.info['name'] and ('webview' in q.info['name'].lower() or 'suzuku' in q.info['name']):print(q.info['name'],' '.join(q.info['cmdline'] or [])[:700])
        raise Exception(f'nao abriu: {str(u)[:500]}, saiu {p.poll()}')
    g=pg[0];g.set_default_timeout(20000);g.on('pageerror',lambda e:erros.append(str(e)));g.on('console',lambda m:m.type in('error','warning') and erros.append(m.text));g.set_viewport_size(dict(width=1380,height=860));g.wait_for_function("typeof V==='object'&&V.lol&&document.querySelector('#nav button')");return p,g
erros=[]
def esp(g,js,t=60,q=''):
    a=time.time()
    while time.time()-a<t:
        if g.evaluate(js):return round(time.time()-a,1)
        time.sleep(.4)
    g.screenshot(path='prints/falhou.png');raise Exception(f"nao veio: {q or js}\n"+g.evaluate("$('#main').innerText")[:600])

def foto(p,n):
    p.screenshot(path=f'prints/{n}.png')
    from PIL import Image
    im=Image.open(f'prints/{n}.png').convert('RGB');im.thumbnail((1000,900));b=io.BytesIO();im.save(b,'JPEG',quality=60);t=base64.b64encode(b.getvalue()).decode()
    for i in range(0,len(t),3000):print('IMG',n,t[i:i+3000])
def paginas():return [x for c in pw.chromium.connect_over_cdp('http://127.0.0.1:9333').contexts for x in c.pages if 'mangadex.org' in x.url]
with sync_playwright() as pw:
    p=abre()
    g=p[1] if isinstance(p,tuple) else p
    if not hasattr(g,'evaluate'):print('abre devolveu',type(g));raise SystemExit(1)
    r=g.evaluate("call('search',{kind:'ler',q:'o começo depois do fim'})");print('busca',[(x['title'],x['source'],x['kind'],(x['cover'] or '')[:40]) for x in r])
    g.evaluate("add('manga')") if False else None
    x=r[0];x.pop('info',None);x.update(status='andamento',progress=4)
    i=g.evaluate("x=>call('save_item',{item:x})",x);g.evaluate("loadItens()");time.sleep(12)
    print('salvo',g.evaluate("i=>loadItens().then(()=>{const x=item(i);return [x.title,x.nome_pt,x.latest,x.link,x.genres,(x.cover||'').slice(0,40)]})",i))
    g.evaluate("i=>ficha(item(i))",i);esp(g,"$('#mdf')&&!$('#mdf').innerText.includes('Procurando')",40);print('ficha',g.evaluate("$('#mdf').innerText").replace('\n',' | '));esp(g,"[...$('#fcapa').querySelectorAll('img')].every(x=>x.complete&&x.naturalWidth>0)",20);g.evaluate("$('#mdf').scrollIntoView({block:'center'})");time.sleep(.5);foto(g,'1-ficha')
    g.evaluate("i=>call('ler',{id:i})",i);t=time.time();l=[]
    while time.time()-t<40 and not l:l=paginas();time.sleep(1)
    print('leitor',[y.url for y in l]);w=l[0];time.sleep(15);foto(w,'2-leitor');print('titulo',w.title(),w.url);print('texto',w.evaluate("document.body.innerText")[:300].replace('\n',' | '))
    t=time.time()
    while time.time()-t<45:
        z=g.evaluate("i=>loadItens().then(()=>[item(i).progress,item(i).last_url])",i)
        if z[0]!=4:break
        time.sleep(3)
    print('marcou',z,'erros',erros)
