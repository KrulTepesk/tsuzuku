import sys;sys.argv=['x'];src=open('.github/prova_base.py',encoding='utf-8').read();exec(src)
import imageio_ffmpeg
from playwright.sync_api import sync_playwright
REPO=os.environ['GITHUB_REPOSITORY'];TOK=os.environ['GH_TOKEN']
def gh(m,p,b=None):
    r=urllib.request.Request('https://api.github.com/repos/'+REPO+p,method=m,data=json.dumps(b).encode() if b else None,headers={'Authorization':'Bearer '+TOK,'Accept':'application/vnd.github+json'})
    try:return json.load(urllib.request.urlopen(r,timeout=30))
    except urllib.error.HTTPError as e:return {'erro':e.code}
def poe(t):
    a=gh('GET','/contents/link-'+os.environ['GITHUB_RUN_ID']+'.txt?ref=correio');b={'message':'link [skip ci]','content':base64.b64encode(t.encode()).decode(),'branch':'correio'}
    if 'sha' in a:b['sha']=a['sha']
    r=gh('PUT','/contents/link-'+os.environ['GITHUB_RUN_ID']+'.txt',b);print('correio',r.get('erro','ok'))
sha=gh('GET','/git/ref/heads/main')['object']['sha'];gh('DELETE','/git/refs/heads/correio') if 0 else None;print(gh('POST','/git/refs',{'ref':'refs/heads/correio','sha':sha}).get('erro','criou'))
W=os.path.join(T,'w');env=prepara('Tsuzuku.exe',W);V=W+'-v';ff=imageio_ffmpeg.get_ffmpeg_exe()
os.makedirs(V+'/NVIDIA/League of Legends');os.makedirs(V+'/NVIDIA/Counter-strike 2')
for k,(j,s) in enumerate((('League of Legends',12),('League of Legends',8),('Counter-strike 2',10))):
    subprocess.run([ff,'-y','-loglevel','error','-f','lavfi','-i',f'testsrc2=s=1920x1080:d={s}:r=60','-f','lavfi','-i',f'sine=440:d={s}','-c:v','libx264','-b:v','14M','-pix_fmt','yuv420p','-c:a','aac',f'{V}/NVIDIA/{j}/{j} 2026.12.31 - 1{k}.00.00.0{k}.DVR.mp4'],check=True)
def cdp(pw,n):
    for _ in range(60):
        try:
            b=pw.chromium.connect_over_cdp('http://127.0.0.1:9333')
            for c in b.contexts:
                for g in c.pages:
                    if n in g.url:return g
        except Exception:pass
        time.sleep(1)
    raise Exception('sem janela')
with sync_playwright() as pw:
    p=subprocess.Popen(['Tsuzuku.exe'],env=env);g=cdp(pw,'tauri.localhost');time.sleep(6)
    try:print('mpv',g.evaluate("call('diminui',{paths:[],menor:false}).then(JSON.stringify,e=>'erro '+e)"))
    except Exception as e:print('mpv',e)
    q=psutil.Process(p.pid);cpu=lambda:sum(q.cpu_times()[:2])
    def ocioso(n):a=cpu();time.sleep(45);print('MEDE',n,'cpu em 45s',round(cpu()-a,2),'s; memoria',round(q.memory_info().rss/1e6),'MB; threads',q.num_threads())
    ocioso('sem celular');print(g.evaluate("(async()=>{conf.visual='cinema';await call('set_setting',{k:'visual',v:'cinema'});await call('cel_conta',{user:'krul',senha:'abacaxi roxo 9'});await call('cel_liga',{on:true});await vai('ajustes');ajS='celular';await render();return 'ok'})()"))
    BX=os.path.join(T,'Baixados do Krul');os.makedirs(BX);import shutil
    for a_,n_ in(('v1.cbr','Kage no Hon Vol. 01.cbr'),('g1.epub','Guardiao v01.epub'),('g2.epub','Guardiao v02.epub')):x_=os.path.join(BX,n_);shutil.copy('.github/prova/'+a_,x_);os.utime(x_,(time.time()-900,)*2)
    def naveg(u):return [x for b in [pw.chromium.connect_over_cdp('http://127.0.0.1:9333')] for c in b.contexts for x in c.pages if u in x.url]
    g.evaluate("call('save_item',{item:{kind:'manga',title:'Kage no Hon',status:'andamento'}})");g.evaluate("call('save_item',{item:{kind:'novel',title:'Guardião da Masmorra',status:'andamento'}}).then(loadItens)")
    for n_ in('Kage no Hon','Guardião da Masmorra'):
        i_=g.evaluate("n=>itens.find(i=>i.title===n).id",n_);ext='Kage' if n_[0]=='K' else 'Guardiao'
        for f_ in sorted(os.listdir(BX)):
            if f_.startswith(ext):print('abre no PC',f_,g.evaluate("p=>call('abre_quadrinho',{path:p}).then(()=>'ok',String)",os.path.join(BX,f_)))
        time.sleep(4)
        for w_ in naveg('pc.html'):
            r_=w_.evaluate("[document.title,[...document.querySelectorAll('.fol img,#t img')].map(x=>x.naturalWidth),document.querySelector('#t')?.innerText.slice(0,60)]");print('janela',w_.url[-14:],r_)
        foto('pc-ler-'+ext)
        for w_ in naveg('pc.html'):
            if 'novel' in w_.url:w_.evaluate("parte(1)");time.sleep(1.5);foto('pc-novel');print('EPUB no Windows',w_.evaluate("[document.querySelector('#t').innerText.length>500,[...document.querySelectorAll('#t img')].map(x=>x.naturalWidth),window.MAL??null,/script|onerror|evil/.test(document.querySelector('#t').innerHTML),getComputedStyle(document.querySelector('#t')).fontFamily]"))
            w_.evaluate("window.__TAURI__.window.getCurrentWindow().close()") if 0 else None
        print('ligou',g.evaluate("i=>call('local_lista',{id:i}).then(r=>JSON.stringify(r.lista.map(x=>[x.nome,x.vol,x.pos])))",i_))
    g.evaluate("window.__TAURI__.core.invoke('pl_janela',{}).catch(()=>{})")
    time.sleep(6);foto('pc-1');n=0;L='';fim=time.time()+38*60;t0=time.time();med=False
    print('conta',g.evaluate("JSON.stringify({l:cel.qr?.link,i:cel.qr?.internet})")[:400])
    while time.time()<fim:
        try:l=g.evaluate("cel?.qr?.link||''")
        except Exception as e:print('perdeu a pagina',e);break
        if l and l!=L:L=l;poe(l)
        if g.evaluate("!!document.querySelector('dialog[open] .celp')"):
            time.sleep(1);n+=1;foto(f'pc-pede{n}');print('PEDIDO',g.evaluate("document.querySelector('.celp').innerText.replaceAll('\\n',' | ')"));g.evaluate("document.querySelector('[data-a=celsim]').click()");time.sleep(3);foto(f'pc-ok{n}')
        a=gh('GET','/contents/fim-'+os.environ['GITHUB_RUN_ID']+'.txt?ref=correio')
        if 'content' in a:
            t=base64.b64decode(a['content']).decode().strip();print('fone disse',t)
            if t.startswith('remove') and not med:
                med=True;print('aparelhos',g.evaluate("JSON.stringify(cel.aparelhos.map(x=>[x.nome,x.onde,x.aberto]))"));ocioso('com um celular dentro');g.evaluate("cel_=cel.aparelhos[0].id;call('cel_tira',{id:cel_})");print('removeu');foto('pc-fim');g.evaluate("A.celapp()");time.sleep(2);foto('pc-baixar');g.evaluate("$('#dlg').close();vai('hoje')");time.sleep(20);ocioso('ligado sem ninguem')
            if t.startswith('fim'):break
        time.sleep(4)
    print('ERROS',g.evaluate("window._er||[]"));mata(p)
