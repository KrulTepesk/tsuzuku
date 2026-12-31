import ctypes.wintypes,os,sys,time,json,sqlite3,subprocess,shutil,ctypes,base64,io,random,struct,zlib,urllib.request,psutil
from PIL import ImageGrab,Image
u=ctypes.windll.user32;u.SetProcessDPIAware()
T=os.environ['RUNNER_TEMP'];tmp=os.environ['TEMP'];os.makedirs('prints',exist_ok=True)
env0=dict(os.environ,TG_AUTOTESTE=os.path.join(T,'x.json'),TG_NVENC=os.path.abspath('nvfalso.dll'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9333')
for h in('HKLM','HKCU'):
    for x in('Tsuzuku.exe','Velho.exe'):subprocess.run(['reg','add',h+r'\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments','/v',x,'/t','REG_SZ','/d','--remote-debugging-port=9333','/f'],check=True,capture_output=True)
v=json.load(open('versao.json',encoding='utf-8'));os.path.exists('Velho.exe') or urllib.request.urlretrieve(v['windows']['url'],'Velho.exe');print('velho',v['versao'],os.path.getsize('Velho.exe'))
def capa(n):
    im=Image.effect_noise((200,280),60).convert('RGB');im=Image.blend(im,Image.new('RGB',im.size,(n*37%255,n*71%255,n*13%255)),.5);b=io.BytesIO();im.save(b,'JPEG',quality=88);return'data:image/jpeg;base64,'+base64.b64encode(b.getvalue()).decode()
def foto(n,reg=None):
    im=ImageGrab.grab();im.save(f'prints/{n}.png');im=im.convert('RGB');im.thumbnail((1280,1000));b=io.BytesIO();im.save(b,'JPEG',quality=62);t=base64.b64encode(b.getvalue()).decode()
    for i in range(0,len(t),3000):print('IMG',n,t[i:i+3000])
def fg():
    b=ctypes.create_unicode_buffer(200);u.GetWindowTextW(u.GetForegroundWindow(),b,200);return b.value
def tecla(*k):
    for x in k:u.keybd_event(x,0,0,0);time.sleep(.05)
    for x in k[::-1]:u.keybd_event(x,0,2,0);time.sleep(.05)
def prepara(exe,W):
    shutil.rmtree(W,ignore_errors=True);V=W+'-v';shutil.rmtree(V,ignore_errors=True);os.makedirs(V)
    env=dict(env0,TG_DIR=W,TG_VIDEOS=V);p=subprocess.Popen([exe,'--bandeja'],env=env);
    for _ in range(40):
        if os.path.exists(W+'/dados.db'):break
        time.sleep(1)
    time.sleep(4);mata(p);c=sqlite3.connect(W+'/dados.db',timeout=20)
    for k,x in(('grava','1'),('g_v','2'),('g_seg','30'),('g_talvez','0'),('g_teste','{"ok":true,"quando":1}'),('g_visto','1'),('vista',versao(exe)),('atualiza','0')):c.execute('INSERT OR REPLACE INTO settings(k,v) VALUES(?,?)',(k,x))
    n=int(time.time())
    for i in range(240):
        k=('anime','manga','serie','filme','manhwa')[i%5];c.execute("INSERT INTO items(kind,title,cover,status,progress,total,updated,link,created) VALUES(?,?,?,?,?,?,?,?,1)",(k,f'Obra numero {i}',capa(i) if i<120 else None,'andamento' if i%3==0 else 'quero',i%9,24,n-i*50,'https://example.com/obra' if i%5<3 else None))
    c.commit();c.close();return env
def versao(e):return v['versao'] if 'Velho' in e else json.load(open('changelog.json',encoding='utf-8'))[0]['versao']
def mata(p):
    try:
        q=psutil.Process(p.pid);l=q.children(recursive=True)+[q]
        for x in l:
            try:x.kill()
            except Exception:pass
    except Exception:pass
    time.sleep(1)
def partes(p):
    r={'app':[p],'janela':[],'gravador':[]}
    for c in p.children(recursive=True):
        try:r['janela' if 'webview' in c.name().lower() else 'gravador'].append(c)
        except Exception:pass
    return r
def mede(p,seg,nome):
    q=psutil.Process(p.pid);ant={};S={'app':[],'janela':[],'gravador':[]};t=time.time()
    for i in range(seg):
        R=partes(q) if i%5==0 else R;agora=time.time();dt=agora-t;t=agora
        for k,l in R.items():
            s=0
            for x in l:
                try:c=x.cpu_times();c=c.user+c.system
                except Exception:continue
                s+=c-ant.get(x.pid,c);ant[x.pid]=c
            if i:S[k].append(s/dt*100)
        time.sleep(1)
    mb={k:round(sum(x.memory_info().private for x in l if x.is_running())/1e6) for k,l in partes(q).items()}
    print(f'MEDE {nome}: '+' | '.join(f"{k} media {sum(s)/len(s):.1f}% p95 {sorted(s)[int(len(s)*.95)]:.0f}% max {max(s):.0f}% mem {mb[k]} MB" for k,s in S.items()),'| total mem',sum(mb.values()),flush=True)
def jogo():
    j=subprocess.Popen(['League of Legends.exe','jogo','900']);l=subprocess.Popen([sys.executable,'.github/lol.py','60','CLASSIC']);return j,l
def cdp(pw,nome,t=20):
    for _ in range(t*2):
        try:
            b=pw.chromium.connect_over_cdp('http://127.0.0.1:9333')
            for c in b.contexts:
                for x in c.pages:
                    if nome in x.url:return x
        except Exception as e:pass
        time.sleep(.5)
    raise Exception('sem pagina '+nome)
modo=sys.argv[1]
for n in('Tsuzuku.exe','Velho.exe','League of Legends.exe'):subprocess.run(['taskkill','/F','/T','/IM',n],capture_output=True)
if modo=='mede':
    for e in('Velho.exe','Tsuzuku.exe'):
        W=os.path.join(T,'m'+e[:3]);env=prepara(e,W);p=subprocess.Popen([e],env=env);time.sleep(14);print(e,'janela na frente:',fg());foto('m-'+e[:3])
        mede(p,30,e+' parado, janela aberta')
        j,l=jogo();time.sleep(22);print('na frente:',fg());mede(p,150,e+' em partida, 2 mortes e 1 clipe')
        for n in(5,):
            for i in range(6):
                c=sqlite3.connect(W+'/dados.db',timeout=20);c.execute('UPDATE items SET updated=updated+1');c.commit();c.close()
        time.sleep(1);r=open(W+'/gravacao.txt',encoding='utf-8').read().split('\n');print('\n'.join('REL '+x for x in r if 'peso' in x or 'PICO' in x or 'morte aos' in x or 'clipe salvo' in x or 'freio' in x or 'erro' in x))
        x=[y for y in r if ' imagens ' in y];print('REL segundos',len(x),x[-1] if x else '')
        for z in(j,l,p):mata(z)
else:
    from playwright.sync_api import sync_playwright
    W=os.path.join(T,'ov');env=prepara('Tsuzuku.exe',W);p=subprocess.Popen(['Tsuzuku.exe','--bandeja'],env=env);time.sleep(6);j,l=jogo();time.sleep(30);hj=u.FindWindowW('jogo',None);W_,H_=u.GetSystemMetrics(0),u.GetSystemMetrics(1);u.SetWindowPos(hj,0,0,0,W_,H_,0);u.SetForegroundWindow(hj);time.sleep(2);print('na frente:',fg());foto('1-jogo')
    with sync_playwright() as pw:
        t=time.time();tecla(0x12,0x76);g=cdp(pw,'overlay.html');print('abriu em',round(time.time()-t,1),'s');time.sleep(3);print('na frente:',fg());foto('2-barra')
        print('texto',g.evaluate("$('#tela').innerText").replace('\n',' | ')[:500]);ms=[x.memory_info().private for x in partes(psutil.Process(p.pid))['janela']];print('memoria do overlay',round(sum(ms)/1e6),'MB')
        t=time.time();tecla(0x12,0x76);time.sleep(.6);print('fechou, na frente:',fg());foto('3-fechou')
        t=time.time();tecla(0x12,0x76);time.sleep(.8);print('reabriu, na frente:',fg());foto('4-reabriu')
        g.evaluate("$('[data-a=painel]').click()");time.sleep(1.5);foto('5-painel');tecla(0x1B);time.sleep(.6);print('esc, na frente:',fg())
        def visual(x):
            c=sqlite3.connect(W+'/dados.db',timeout=20);c.execute("INSERT OR REPLACE INTO settings(k,v) VALUES('visual',?)",(x,));c.commit();c.close()
        def aviso(x):
            visual(x);u.SetForegroundWindow(u.FindWindowW('jogo',None));time.sleep(1);q=psutil.Process(p.pid);a0=sum(q.cpu_times()[:2]);tecla(0x12,0x77)
            for i in range(60):
                time.sleep(.2);h=u.FindWindowW('TsuzukuAviso',None)
                if h and u.IsWindowVisible(h):
                    time.sleep(.6);foto('6-aviso-'+x);r=ctypes.wintypes.RECT();u.GetWindowRect(h,ctypes.byref(r));time.sleep(3.2);print('aviso',x or 'classico','depois de',round((i+1)*.2,1),'s em',r.left,r.top,r.right,r.bottom,'; na frente:',fg(),'; processador do app',round(sum(q.cpu_times()[:2])-a0,2),'s; sumiu',not(u.FindWindowW('TsuzukuAviso',None) and u.IsWindowVisible(h)));break
            else:print('ERRO sem aviso',x)
        for x in('','manga','rpg','blocos'):aviso(x)
        visual('');tecla(0x12,0x76);time.sleep(2);g=cdp(pw,'overlay.html')
        print('ARTE',g.evaluate("""async()=>{const o=[];for(const[k,t,s,i]of[['filme','Duna','imdb','tt1160419'],['serie','Ruptura','tvmaze','44933'],['manga','Berserk','anilist','30002'],['anime','Frieren e a Jornada para o Além','anilist','154587']]){try{await call('save_item',{item:{kind:k,title:t,source:s,source_id:i,status:'andamento',link:'https://example.com/x',progress:k==='filme'?0:3,season:1,total:k==='filme'?null:28}});await new Promise(r=>setTimeout(r,1100));o.push(t)}catch(e){o.push(String(e))}}return o}"""))
        for x in('','cinema','manga','rpg','caderno','neon'):
            visual(x);g.evaluate("window._er=[]");g.reload();time.sleep(5);g=cdp(pw,'overlay.html');foto('b-'+x);print('texto',x,g.evaluate("[innerWidth,innerHeight,getComputedStyle(document.querySelector('.heroi h2')||document.body).fontFamily,$('.heroi').className,$('#tela').innerText.slice(0,160).replaceAll('\\n',' | ')]"))
            if x in('','cinema','manga'):g.evaluate("$('[data-a=painel]').click()");time.sleep(2);foto('p-'+x);g.evaluate("(document.querySelector('.hl [data-a=barra]')||$('[data-a=barra]')).click()");time.sleep(1)
        visual('');g.reload();time.sleep(4);tecla(0x12,0x76);time.sleep(1)
        time.sleep(4);tecla(0x12,0x76);time.sleep(3);g=cdp(pw,'overlay.html');g.evaluate("$('[data-a=ver]').click()");time.sleep(3);foto('7-video');print('video',g.evaluate("(()=>{const v=$('#vid');return[v.readyState,v.currentTime,v.duration,v.error&&v.error.message]})()"));g.evaluate("$('[data-a=fver]').click()");g.evaluate("$('[data-a=barra]').click()");time.sleep(1)
        g.evaluate("$$('[data-a=obra]').find(b=>its.some(i=>i.id==b.dataset.id&&LER.includes(i.kind)&&i.link)).click()");time.sleep(9);print('junto',g.evaluate('jt'),'avisos',g.evaluate("$('#avisos').innerText"));foto('8-leitor')
        if g.evaluate('!!jt'):
            g.evaluate("const r=$('#tr');r.value=50;r.dispatchEvent(new Event('input',{bubbles:true}))");time.sleep(1);foto('9-transparente');g.evaluate("$('[data-a=canto]').click()");time.sleep(1.5);print('canto, na frente:',fg());foto('10-canto')
        
        time.sleep(9);print('memoria da janela depois de fechar',round(sum(x.memory_info().private for x in partes(psutil.Process(p.pid))['janela'])/1e6),'MB')
    r=open(W+'/gravacao.txt',encoding='utf-8').read().split('\n');print('\n'.join('REL '+x for x in r if 'peso' in x or 'PICO' in x or 'clipe salvo' in x));print('vivo',p.poll())
    for z in(j,l,p):mata(z)
