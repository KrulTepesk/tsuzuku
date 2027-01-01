import subprocess,time,json,os,base64,urllib.request,urllib.error,io,sys
import websocket
from PIL import Image
REPO=os.environ['GITHUB_REPOSITORY'];TOK=os.environ['GH_TOKEN'];K='com.krul.tsuzuku'
def gh(m,p,b=None):
    r=urllib.request.Request('https://api.github.com/repos/'+REPO+p,method=m,data=json.dumps(b).encode() if b else None,headers={'Authorization':'Bearer '+TOK,'Accept':'application/vnd.github+json'})
    try:return json.load(urllib.request.urlopen(r,timeout=30))
    except urllib.error.HTTPError as e:return {'erro':e.code}
def diz(t):
    a=gh('GET','/contents/fim-'+os.environ['GITHUB_RUN_ID']+'.txt?ref=correio');b={'message':'x [skip ci]','content':base64.b64encode(t.encode()).decode(),'branch':'correio'}
    if 'sha' in a:b['sha']=a['sha']
    print('disse',t,gh('PUT','/contents/fim-'+os.environ['GITHUB_RUN_ID']+'.txt',b).get('erro','ok'))
sh=lambda c,t=60:subprocess.run(['adb','shell',c],capture_output=True,text=True,timeout=t).stdout.strip()
def foto(n):
    b=subprocess.run(['adb','exec-out','screencap','-p'],capture_output=True).stdout
    try:im=Image.open(io.BytesIO(b)).convert('RGB')
    except Exception as e:return print('sem foto',n,e)
    im.thumbnail((520,1200));o=io.BytesIO();im.save(o,'JPEG',quality=70);t=base64.b64encode(o.getvalue()).decode()
    for i in range(0,len(t),3000):print('IMG',n,t[i:i+3000])
import atexit
LC=subprocess.Popen('adb logcat -v time > /tmp/lc.txt 2>&1',shell=True)
def acaba():
    print(subprocess.run("free -m|head -2; sudo dmesg|tail -5; pgrep -af qemu|cut -c1-90; ls -la /tmp/android-runner; grep -nE 'FATAL|crash|SIGSEGV|SIGABRT|lowmemory|tombstone|F/' /tmp/lc.txt|tail -25; echo ---; grep -nE 'Killing|has died|Force stop|ActivityManager.*krul|webview.*(updat|chang)' /tmp/lc.txt|tail -25; echo ---; tail -3 /tmp/lc.txt",shell=True,capture_output=True,text=True).stdout[-6000:]);diz('fim')
atexit.register(acaba);sh('wm size 720x1560');sh('wm density 320');sh('settings put secure immersive_mode_confirmations confirmed')
print(subprocess.run(['adb','install','-r','-g',os.environ['APK']],capture_output=True,text=True).stdout);sh('logcat -c');sh('settings put global device_name "Galaxy de Teste"')
def link():
    a=gh('GET','/contents/link-'+os.environ['GITHUB_RUN_ID']+'.txt?ref=correio')
    return base64.b64decode(a['content']).decode() if 'content' in a else None
def espera_link(t):
    i=time.time()
    while time.time()-i<t:
        l=link()
        if l:return l
        time.sleep(3)
l=espera_link(1500);time.sleep(5)
print(sh(f'am start -W -n {K}/.MainActivity'));time.sleep(12);foto('f1-abre');print(sh('logcat -d -s Tsuzuku:E AndroidRuntime:E')[-1500:])
class Pag:
    def __init__(s):
        pid=sh(f'pidof {K}');subprocess.run(['adb','forward','tcp:9222',f'localabstract:webview_devtools_remote_{pid}'])
        l=json.load(urllib.request.urlopen('http://127.0.0.1:9222/json',timeout=10));print([x['url'][:30] for x in l]);s.w=websocket.create_connection(l[0]['webSocketDebuggerUrl'],timeout=90,suppress_origin=True);s.n=0
    def __call__(s,e):
        s.n+=1;s.w.send(json.dumps({'id':s.n,'method':'Runtime.evaluate','params':{'expression':e,'awaitPromise':True,'returnByValue':True,'userGesture':True}}))
        while True:
            r=json.loads(s.w.recv())
            if r.get('id')==s.n:r=r['result'];return r['exceptionDetails'].get('exception',{}).get('description','erro')[:300] if 'exceptionDetails' in r else r['result'].get('value')
def ate(f,t=60,n=''):
    i=time.time()
    while time.time()-i<t:
        try:
            r=f()
            if r:return r
        except Exception:pass
        time.sleep(1)
    print('ERRO esperou',n);foto('erro-'+n);return None
OK=lambda n,c,x='':print(('OK   ' if c else 'FALHOU ')+n,x)
g=ate(Pag,60,'pagina');g("window._er=[];addEventListener('error',e=>e.message&&_er.push(e.message));addEventListener('unhandledrejection',e=>_er.push(String(e.reason)))")
OK('tela de entrada','Ler o código' in g("$('#tela').innerText"));print('webview',g("navigator.userAgent")[-60:])
# de fora do app ninguem fala com o servidor da tela
u=g('location.href');porta=u.split('/')[2].split(':')[1];x=sh(f"printf 'GET / HTTP/1.1\\r\\nHost: 127.0.0.1:{porta}\\r\\n\\r\\n' | nc -w 3 127.0.0.1 {porta} | head -1");OK('outro app nao entra','403' in x,x)
time.sleep(5);t=time.time();l=link() or l;print('link',l[:60]);g(f"foiLido({json.dumps(l)})");r=ate(lambda:g("ent.passo==='senha'||ent.erro"),60,'senha');OK('achou o PC pela internet',r is True,(r,round(time.time()-t,1),'s'));foto('f2-senha')
g("$('#fe').u.value='krul';$('#fe').s.value='errada123';$('#fe').requestSubmit()");OK('senha errada',ate(lambda:'errados' in (g('ent.erro')or''),40,'errada'),g('ent.erro'))
g("$('#fe').u.value='krul';$('#fe').s.value='abacaxi roxo 9';$('#fe').requestSubmit()");ate(lambda:g("ent.passo==='espera'"),60,'numero');foto('f3-numero')
OK('entrou',ate(lambda:g("pilha.at(-1).t==='inicio'&&!!D.inicio"),90,'entrou'));time.sleep(5);foto('f4-inicio');g("pilha.at(-1).t")=='inicio' or sys.exit('nao entrou');print('vivo',sh('echo sim'));t=time.time()
print('estado',g("pede('GET','l/estado').then(JSON.stringify)"));OK('visual do PC',g("document.documentElement.dataset.tema")=='cinema');print('obras',g("D.inicio.itens.length"))
for p in('clipes','estante','jogos','musicas'):
    a=time.time();g(f"vai('{p}')");ate(lambda:g("!document.querySelector('.esp')"),40,p);print(p,round(time.time()-a,1),'s');time.sleep(3);foto('f5-'+p)
OK('clipes',g("clipes().length")==3,g("clipes().map(c=>c.nome+' '+c.jogo).join(' | ')"));OK('miniaturas',ate(lambda:g("vai('clipes');1") and time.sleep(4) is None and g("[...document.querySelectorAll('.mi img')].filter(i=>i.naturalWidth>0).length")>=1,60,'mini'))
for q in('original','menor'):
    a=time.time();g(f"est.qual='{q}';vai('clipe',clipes()[0].id)");time.sleep(1);b=ate(lambda:g("$('#vid').src&&$('#vid').readyState>=3"),120,'video '+q);print(q,'pronto em',round(time.time()-a,1),'s',g("$('#qtx').textContent"));g("$('#vid').muted=true;$('#vid').play()");time.sleep(4);r=g("[$('#vid').currentTime,$('#vid').videoWidth,$('#vid').videoHeight,$('#vid').error?.code]");OK('toca '+q,isinstance(r,list) and r[0]>1.2,r);foto('f6-'+q)
g("$('#vid').currentTime=9");time.sleep(3);OK('pula no video',(g("$('#vid').currentTime")or 0)>=9 or g("$('#vid').ended"),g("$('#vid').currentTime"))
g("A.cheia()");time.sleep(3);foto('f7-cheia');print('gira',sh("dumpsys window | grep -m1 mCurrentRotation"));sh('input keyevent 4');time.sleep(2);OK('voltar sai da tela cheia',g("!document.fullscreenElement&&pilha.at(-1).t==='clipe'"));foto('f7b-saiu')
g("$('#vid').pause();$('[data-a=salvar]').click()");OK('salva na galeria',ate(lambda:'Tsuzuku' in sh('content query --uri content://media/external/video/media --projection _display_name:relative_path:_size'),90,'salvar'),sh('content query --uri content://media/external/video/media --projection _display_name:relative_path:_size'));time.sleep(1);foto('f8-salvo');print(g("$('#av').innerText"))
g("$('[data-a=enviar]').click()");OK('abre o enviar',ate(lambda:any(x in sh('dumpsys activity activities | grep -m3 -i resumed') for x in('Chooser','Resolver','intentresolver')),60,'enviar'),sh('dumpsys activity activities | grep -m2 -i resumed'));time.sleep(2);foto('f9-enviar');sh('input keyevent 4');time.sleep(2)
g("$('[data-a=estrela]').click()");time.sleep(2);OK('estrela',g("D.clipes.clipes.some(c=>c.fav)"))
g("vai('obra',vendo()[0].id)");time.sleep(3);n=g("D.inicio.itens.find(x=>x.id==pilha.at(-1).id).progress");g("$('.cn .p').click()");time.sleep(3);OK('marca mais um',g("D.inicio.itens.find(x=>x.id==pilha.at(-1).id).progress")==n+1);g("$$('.nts button')[8].click()");time.sleep(2);foto('f10-obra')
sh('input keyevent 4');time.sleep(1);print('voltar vai para',g("pilha.at(-1).t"))
sh('input keyevent 3');time.sleep(75);sh(f'am start -n {K}/.MainActivity');time.sleep(2);a=time.time();g("V.clipes=0;V.inicio=0;carregaT(1)");OK('volta depois de dormir',ate(lambda:g("pede('GET','pc/clipes').then(x=>x.clipes.length===3)"),60,'dormiu'),round(time.time()-a,1))
sh('svc wifi disable');sh('svc data disable');time.sleep(4);g("vai('inicio');V.inicio=0;carregaT(1)");OK('sem internet mostra o guardado',ate(lambda:g("fora&&!!$('.sem-pc')&&!!$('.her')"),90,'offline'));foto('f11-fora');sh('svc wifi enable');sh('svc data enable');OK('volta sozinho',ate(lambda:g("V.inicio=0;carregaT(1);!fora"),120,'online'));foto('f12-voltou')
r=ate(lambda:g("pede('GET','l/estado').then(x=>x.caminho)"),20);print('CAMINHO',r)
a=time.time();n=g("(async()=>{const c=clipes()[0],r=await fetch('pc/video/'+c.id);return(await r.arrayBuffer()).byteLength})()");d=time.time()-a;print('VELOCIDADE',round(n/1e6,1),'MB em',round(d,1),'s =',round(n*8/1e6/d,1),'Mbps')
print('memoria do app',sh(f"dumpsys meminfo {K} | grep -m1 'TOTAL PSS'"))
sh(f'am force-stop {K}');sh(f'am start -W -n {K}/.MainActivity');time.sleep(6);g=ate(Pag,40,'reabre');OK('reabre ja dentro',ate(lambda:g("pilha.at(-1).t==='inicio'&&!!D.inicio"),40,'reabre2'));OK('continua permitido',ate(lambda:g("pede('GET','pc/clipes').then(x=>x.clipes.length===3)"),60,'permitido'))
# operadora que nao deixa ligar direto: sem UDP so sobra o caminho de reserva
subprocess.run(['adb','root'],timeout=30);time.sleep(6);subprocess.run(['adb','wait-for-device'],timeout=60)
for v in('iptables','ip6tables'):print(sh(f'{v} -I OUTPUT -p udp -j DROP 2>&1; {v} -I OUTPUT -p udp --dport 53 -j ACCEPT 2>&1'))
sh(f'am force-stop {K}');sh(f'am start -W -n {K}/.MainActivity');time.sleep(5);g=ate(Pag,40,'reserva');a=time.time();OK('entra sem conexao direta',ate(lambda:g("pede('GET','pc/clipes').then(x=>x.clipes.length===3)"),90,'reserva2'),round(time.time()-a,1));print('CAMINHO',g("pede('GET','l/estado').then(x=>x.caminho)"))
g("vai('clipes');est.qual='auto';vai('clipe',clipes()[0].id)");a=time.time();time.sleep(4);foto('p1-carrega');ate(lambda:g("$('#vid').src.startsWith('blob:')&&$('#vid').readyState>=3"),200,'video reserva');print('leve pronto em',round(time.time()-a,1),g("$('#qtx').textContent"));g("$('#vid').muted=true;$('#vid').play()");time.sleep(7);r=g("[$('#vid').currentTime,$('#vid').videoHeight,$('#vid').duration]");OK('toca pelo caminho de reserva',isinstance(r,list) and r[0]>5,r);foto('p2-leve')
a=time.time();OK('listas pelo caminho de reserva',ate(lambda:g("pede('GET','pc/inicio').then(x=>x.itens.length===240)"),60,'listas'),round(time.time()-a,1));g("vai('estante')");time.sleep(8);foto('p3-estante')
[sh(f'{v} -D OUTPUT 1; {v} -D OUTPUT 1') for v in('iptables','ip6tables')];a=time.time();r=ate(lambda:g("pede('GET','pc/clipes').then(()=>pede('GET','l/estado')).then(x=>x.caminho==='direto')"),60,'direto');print('voltou ao direto',r,round(time.time()-a,1))
diz('remove');r=ate(lambda:g("V.inicio=0;carregaT(1);pilha.at(-1).t==='entrar'"),200,'removido');time.sleep(1);OK('removido no PC sai na hora',r,g("ent.erro"));foto('f13-removido');OK('apagou o guardado',g("pede('GET','g/clipes')") is None)
print('erros da tela',g("window._er||[]"));print(sh('logcat -d -s Tsuzuku:E AndroidRuntime:E')[-1500:])
# o app como vai ser publicado (encolhido, sem depuracao)
sh(f'pm uninstall {K}');print(subprocess.run(['adb','install','-g',os.environ['APK'].replace('debug/app-debug','release/app-release')],capture_output=True,text=True).stdout)
sh('logcat -c');print(sh(f'am start -W -n {K}/.MainActivity').splitlines()[-3:]);time.sleep(9);foto('r1-abre')
sh('uiautomator dump /sdcard/u.xml');x=sh('cat /sdcard/u.xml')
import re
m=re.search(r'text="Ler o c.digo"[^>]*bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"',x);OK('botao na versao final',bool(m))
if m:
    c=list(map(int,m.groups()));sh(f'input tap {(c[0]+c[2])//2} {(c[1]+c[3])//2}');time.sleep(5);foto('r2-leitor');print(sh('dumpsys activity activities | grep -m1 topResumed'));sh('input keyevent 4');time.sleep(2);foto('r3-voltou')
OK('sem queda na versao final',not sh('logcat -d -s AndroidRuntime:E'),sh('logcat -d -s AndroidRuntime:E')[-900:]);print(sh('run-as com.krul.tsuzuku ls 2>&1'))
