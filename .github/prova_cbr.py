import sys;sys.argv=['x'];exec(open('.github/prova_base.py',encoding='utf-8').read())
import winreg,shutil
from playwright.sync_api import sync_playwright
W=os.path.join(T,'w');env=prepara('Tsuzuku.exe',W);D=os.path.join(T,'Mangás do Krul');os.makedirs(D)
for a,n in(('a','Kage no Hon Vol. 01'),('b','Kage no Hon Vol. 02'),('c','Kage no Hon Vol. 03'),('s','Trancado 01')):shutil.copy(f'.github/prova/{a}.cbr',os.path.join(D,n+'.cbr'))
def pg(pw,n,t=40):
    for _ in range(t):
        try:
            b=pw.chromium.connect_over_cdp('http://127.0.0.1:9333')
            for c in b.contexts:
                for g in c.pages:
                    if n in g.url:return g
        except Exception:pass
        time.sleep(1)
    return None
OK=lambda n,c,x='':print(('OK   ' if c else 'FALHOU ')+n,x)
def img(g):
    for _ in range(60):
        r=g.evaluate("[...document.querySelectorAll('.fol img')].map(x=>[x.complete,x.naturalWidth])")
        if r and all(x[0] and x[1] for x in r):return r
        time.sleep(.3)
    return g.evaluate("document.querySelector('#m').innerText")
def reg(k,n=''):
    try:return winreg.QueryValueEx(winreg.OpenKey(winreg.HKEY_CURRENT_USER,'Software\\Classes\\'+k),n)[0]
    except OSError as e:return None
with sync_playwright() as pw:
    p=subprocess.Popen(['Tsuzuku.exe'],env=env);g=pg(pw,'tauri.localhost');time.sleep(5);g.evaluate("call('save_item',{item:{kind:'manga',title:'Kage no Hon',status:'andamento',progress:0}}).then(loadItens)")
    cmd=reg('Tsuzuku.Quadrinho\\shell\\open\\command');OK('abrir com',cmd and cmd.endswith('"%1"') and reg('.cbr\\OpenWithProgids','Tsuzuku.Quadrinho') is not None and reg('.cbz\\OpenWithProgids','Tsuzuku.Quadrinho') is not None,cmd);OK('nao virou o padrao',reg('.cbr') is None)
    for i,n in enumerate(('01','02','03')):
        t=time.time();subprocess.run(['Tsuzuku.exe',os.path.join(D,f'Kage no Hon Vol. {n}.cbr')],env=env,timeout=30);m=pg(pw,'mangapc');time.sleep(1.5);r=img(m);OK('abre volume '+n+' com o app aberto',isinstance(r,list),(r,round(time.time()-t,1),m.evaluate("document.querySelector('#cap').selectedOptions[0].text")))
    foto('c1');m.evaluate("anda(1)");time.sleep(1);print(img(m),m.evaluate("document.querySelector('#pg').textContent"))
    OK('senha',"tem senha" in g.evaluate("call('abre_quadrinho',{path:%s}).then(()=>'abriu',e=>String(e))"%json.dumps(os.path.join(D,'Trancado 01.cbr'))))
    print('ligou',g.evaluate("call('local_lista',{id:itens.find(i=>i.title==='Kage no Hon').id}).then(r=>JSON.stringify(r.lista.map(x=>[x.nome,x.vol,x.pos])))"))
    g.evaluate("loadItens().then(()=>vai('mangas'))");time.sleep(2);foto('c2');mata(p);time.sleep(2)
    # app fechado: abre so o leitor
    p=subprocess.Popen(['Tsuzuku.exe',os.path.join(D,'Kage no Hon Vol. 01.cbr')],env=env);m=pg(pw,'mangapc');OK('dois cliques com o app fechado',bool(m) and isinstance(img(m),list));time.sleep(2);foto('c3')
    b=pw.chromium.connect_over_cdp('http://127.0.0.1:9333');print('janelas',[x.url for c in b.contexts for x in c.pages]);mata(p)
