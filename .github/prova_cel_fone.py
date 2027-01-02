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
atexit.register(acaba);sh('wm size 720x1560');sh('wm density 320');sh('settings put global hide_error_dialogs 1');sh('settings put secure immersive_mode_confirmations confirmed')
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
for p in('clipes','estante'):g(f"vai('{p}')");time.sleep(3);foto('f5-'+p)
OK('clipes',g("clipes().length")==3)
ab=lambda t:g("vai('obra',obras().find(i=>nomeO(i)==='%s').id)"%t)
# Continuar da tela Inicio: abre o leitor, nao o site
g("window.SAIU='';const P0=P.abrir;P.abrir=u=>{SAIU=u}");g("vai('inicio')");time.sleep(3);g("for(const x of D.inicio.itens){x.updated=x.title==='Kage no Hon'?9e9:1;if(x.title==='Kage no Hon')x.link='https://mangadex.org/title/aaaa'};V.inicio=Date.now();desenha()")
time.sleep(1);foto('i1-inicio');bx=json.loads(g("(r=>JSON.stringify([(r.x+r.width/2)*devicePixelRatio,(r.y+r.height/2)*devicePixelRatio]))($('.her .ac .bt').getBoundingClientRect())"));print('botao',bx)
tt=json.loads(g("JSON.stringify([innerHeight*devicePixelRatio])"))[0];barra=sh("dumpsys window | grep -m1 -oE 'statusBars[^]]*'");print('tela',tt,barra,g("screen.height*devicePixelRatio"))
import re as _r
topo=int(sh("dumpsys window windows | grep -m1 -oE 'statusBars frame=\\[0,0\\]\\[[0-9]+,[0-9]+' | grep -oE '[0-9]+$'") or 48)
sh(f'input tap {int(bx[0])} {int(bx[1]+topo)}');OK('Continuar abre o leitor',ate(lambda:g("pilha.at(-1).t==='ler'&&$('#lm .uma')?.naturalWidth>0"),60,'continuar'),(g("$('#ln')?.textContent"),'site:',g('SAIU')));foto('i2-leitor')
sh('input keyevent 4');time.sleep(2);OK('voltar cai na Inicio',g("pilha.at(-1).t")=='inicio')
g("window.PV=P.versao;P.versao=()=>'0.23.0';desenha()");time.sleep(1);foto('i3-aviso');OK('aviso de versao velha','Atualize o app' in g("$('#tela').innerText"));g("P.versao=PV;desenha()");OK('sem aviso na mesma versao','Atualize o app' not in g("$('#tela').innerText"),(g('P.versao()'),g('D.inicio.versao')))
ab('Kage no Hon');OK('o PC tem o manga',ate(lambda:g("!!$('.bt.p[data-v=ler]')"),40,'caps'),g("$('.lcs')?.innerText"));time.sleep(1);foto('m1-ficha')
a=time.time();g("$('.bt.p[data-v=ler]').click()");OK('abre o CBR',ate(lambda:g("$('#lm .uma')?.naturalWidth>0"),60,'cbr'),(round(time.time()-a,1),g("[$('#lm .uma')?.naturalWidth,L.q]")));time.sleep(1);foto('m2-pagina')
tam=list(map(int,sh('wm size').split()[-1].split('x')));tq=lambda x,y=.5:sh(f'input tap {int(tam[0]*x)} {int(tam[1]*y)}')
tq(.1);time.sleep(2);OK('dedo passa a pagina',g("L.pag")==1,g("$('#lp').textContent"));sh(f'input swipe {int(tam[0]*.2)} {tam[1]//2} {int(tam[0]*.8)} {tam[1]//2} 150');time.sleep(2);OK('arrastar passa',g("L.pag")==2,g("L.pag"))
subprocess.run(['adb','shell',f'input tap {tam[0]//2} {tam[1]//2} & sleep 0.09; input tap {tam[0]//2} {tam[1]//2}']);time.sleep(1.5);print('dois toques',g("$('#lm').className"));foto('m3-zoom');g("$('#lm').classList.remove('z')");tq(.5);time.sleep(1);foto('m4-limpo')
OK('tela nao apaga','KEEP_SCREEN_ON' in sh('dumpsys window windows | grep -A30 krul | grep -i fl='));g("lPaginas(L.n-1)");time.sleep(3);sh('input keyevent 4');time.sleep(2);OK('voltar sai do leitor',g("pilha.at(-1).t")=='obra');OK('marcou lido',ate(lambda:g("pede('GET','pc/caps/'+pilha.at(-1).id).then(r=>r.caps[0].visto)"),20,'lido'))
ab('Guardião da Masmorra');ate(lambda:g("!!$('.bt.p[data-v=ler]')"),40,'caps2');g("$('.bt.p[data-v=ler]').click()");OK('abre a novel',ate(lambda:g("$('#lm article img')?.naturalWidth>0"),60,'epub'));foto('n1-capa');g("A.lprox()");time.sleep(3);foto('n2-texto');OK('texto limpo',g("window.MAL===undefined&&!/<script|onerror|iframe|evil/.test($('#lm').innerHTML)&&$('#lm').innerText.includes('vento')"))
sh(f'input swipe {tam[0]//2} {int(tam[1]*.8)} {tam[0]//2} {int(tam[1]*.2)} 300');time.sleep(2);OK('rola com o dedo',g("$('#lm').scrollTop")>100,g("$('#lp').textContent"));g("lc.cor='sepia';lVeste()");time.sleep(1);foto('n3-sepia');g("A.lind()");time.sleep(1);foto('n4-indice');sh('input keyevent 4');time.sleep(1);OK('voltar fecha o indice',g("!$('#fo').open&&pilha.at(-1).t==='ler'"))
# sem UDP: paginas pelo servidor de passagem
subprocess.run(['adb','root'],timeout=30);time.sleep(6);subprocess.run(['adb','wait-for-device'],timeout=60)
for v in('iptables','ip6tables'):sh(f'{v} -I OUTPUT -p udp -j DROP 2>&1; {v} -I OUTPUT -p udp --dport 53 -j ACCEPT 2>&1')
sh(f'pm clear-cache {K}');sh(f'am force-stop {K}');sh(f'am start -W -n {K}/.MainActivity');time.sleep(5);g=ate(Pag,40,'reserva');ate(lambda:g("pede('GET','pc/caps/'+obras().find(i=>nomeO(i)==='Kage no Hon').id).then(x=>x.caps.length>0)"),90,'reserva2');ab('Kage no Hon');ate(lambda:g("!!$('.lcs [data-v=ler]')"),40,'caps3');OK('volume lido nao inventa capitulo','tudo o que está no PC' in g("$('#tela').innerText"));print('CAMINHO',g("caminho()"))
a=time.time();g("$('.lcs [data-v=ler]').click()");r=ate(lambda:g("$('#lm .uma')?.naturalWidth>0"),60,'cbr leve');g("lUma(4)");b=time.time();r2=ate(lambda:g("$('#lm .uma')?.complete&&$('#lm .uma')?.naturalWidth>0"),60,'pag leve');OK('le pelo caminho lento',r and r2,(round(b-a,1),round(time.time()-b,1),g("[L.q,$('#lm .uma')?.naturalWidth]")))
[sh(f'{v} -D OUTPUT 1; {v} -D OUTPUT 1') for v in('iptables','ip6tables')]
sh('svc wifi disable');sh('svc data disable');sh('cmd connectivity airplane-mode enable');time.sleep(3);ab('Guardião da Masmorra');time.sleep(2);a=time.time();g("vai('ler',capsDe(obras().find(i=>nomeO(i)==='Guardião da Masmorra')).find(c=>c.vol===2).k)");OK('sem internet abre o que ja leu',ate(lambda:g("!!$('#lm article')"),40,'offline'),round(time.time()-a,1));foto('n5-sem-net');a=time.time();g("vai('ler',capsDe(obras().find(i=>nomeO(i)==='Guardião da Masmorra')).find(c=>c.vol===1).k)");print('o que nao leu',ate(lambda:g("$('#lm .bt')&&$('#lm').innerText"),45,'naoleu'),round(time.time()-a,1))
print('erros da tela',g("window._er||[]"));print(sh('logcat -d -s Tsuzuku:E AndroidRuntime:E')[-900:])
