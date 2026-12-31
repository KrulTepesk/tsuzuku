import os,sys,time,json,sqlite3,subprocess,shutil,ctypes,base64,io,random,struct,zlib,urllib.request,psutil
from PIL import ImageGrab,Image
u=ctypes.windll.user32;u.SetProcessDPIAware()
T=os.environ['RUNNER_TEMP'];tmp=os.environ['TEMP'];os.makedirs('prints',exist_ok=True)
env0=dict(os.environ,TG_AUTOTESTE=os.path.join(T,'x.json'),TG_NVENC=os.path.abspath('nvfalso.dll'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9333')
for h in('HKLM','HKCU'):
    for x in('Tsuzuku.exe','Velho.exe'):subprocess.run(['reg','add',h+r'\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments','/v',x,'/t','REG_SZ','/d','--remote-debugging-port=9333','/f'],check=True,capture_output=True)
v={"versao":"0"}
def capa(n):
    im=Image.effect_noise((200,280),60).convert('RGB');im=Image.blend(im,Image.new('RGB',im.size,(n*37%255,n*71%255,n*13%255)),.5);b=io.BytesIO();im.save(b,'JPEG',quality=88);return'data:image/jpeg;base64,'+base64.b64encode(b.getvalue()).decode()
def foto(n,reg=None):
    im=ImageGrab.grab();im.save(f'prints/{n}.png');im=im.convert('RGB');im.thumbnail((900,700));b=io.BytesIO();im.save(b,'JPEG',quality=62);t=base64.b64encode(b.getvalue()).decode()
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

from playwright.sync_api import sync_playwright
W=T+'/vis';env=prepara('Tsuzuku.exe',W)
c=sqlite3.connect(W+'/dados.db',timeout=20);c.execute("UPDATE items SET status='andamento',progress=5,total=12 WHERE id<=8");c.execute("UPDATE items SET status='completo' WHERE id BETWEEN 9 AND 40");c.commit();c.close()
p=subprocess.Popen(['Tsuzuku.exe'],env=env);time.sleep(9)
with sync_playwright() as pw:
    for _ in range(30):
        try:b=pw.chromium.connect_over_cdp('http://127.0.0.1:9333');break
        except Exception:time.sleep(1)
    g=[x for k in b.contexts for x in k.pages if 'index' in x.url or x.url.endswith('/')][0];er=[];g.on('pageerror',lambda e:er.append(str(e)[:200]));print('UA',g.evaluate('navigator.userAgent'),g.evaluate('[innerWidth,innerHeight]'))
    g.evaluate("if($('#dlg').open)$('#dlg').close()")
    print('ARTE',g.evaluate('''async()=>{const o=[];for(const[k,t,s,i]of[['anime','Frieren','anilist','154587'],['manga','Berserk','anilist','30002'],['serie','Ruptura','tvmaze','44933'],['filme','Duna','imdb','tt1160419'],['jogo','Hades','steam','1145360'],['jogo','Hades II','steam','1145350'],['jogo','CS2','steam','730']]){const id=await call('save_item',{item:{kind:k,title:t,source:s,source_id:i,status:'andamento',progress:k==='jogo'||k==='filme'?0:3,season:1}});let u;try{u=await call('obra_arte',{id:id.id??id})}catch(e){u='ERRO '+e}let m='';if(u&&u.startsWith('http'))m=await new Promise(r=>{const x=new Image();x.onload=()=>r(x.naturalWidth+'x'+x.naturalHeight);x.onerror=()=>r('NAO ABRE');x.src=u});o.push([t,JSON.stringify(id).slice(0,20),u,m])}await loadItens();return o}'''))
    for v in g.evaluate('Object.keys(VIS)'):
        g.evaluate("v=>A.visual({dataset:{v}})",v);g.evaluate("vai('hoje')");time.sleep(3);n=v or 'classico';foto('v_'+n)
        ruim=[]
        for a in g.evaluate('Object.keys(PAG)'):
            g.evaluate("a=>vai(a)",a);time.sleep(.5);m=g.evaluate("[$('#main').scrollWidth-$('#main').clientWidth,document.documentElement.scrollWidth-innerWidth]")
            if m[0]>1 or m[1]>1:ruim.append((a,m))
        g.evaluate("vai('hoje')");time.sleep(2);print('ABAS',n,'ruins',ruim,'erros',er);er.clear()
        mede(p,14,n+' parado')
        g.evaluate("window._s=setInterval(()=>{const m=$('#main');m.scrollTop=(m.scrollTop+40)%Math.max(1,m.scrollHeight-m.clientHeight)},33)");mede(p,9,n+' rolando');g.evaluate("clearInterval(_s);$('#main').scrollTop=0")
    g.evaluate("A.visual({dataset:{v:'cinema'}})");time.sleep(1);b.close()
mata(p);p=subprocess.Popen(['Tsuzuku.exe'],env=env);time.sleep(9);foto('reabriu');mata(p)
