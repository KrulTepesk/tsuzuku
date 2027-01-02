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
