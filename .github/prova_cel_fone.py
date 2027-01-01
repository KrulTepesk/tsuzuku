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
    print(subprocess.run("free -m|head -2; sudo dmesg|tail -5; pgrep -af qemu|cut -c1-90; ls -la /tmp/android-runner; grep -nE 'FATAL|crash|SIGSEGV|SIGABRT|lowmemory|tombstone|F/' /tmp/lc.txt|tail -25; echo ---; grep -nE 'Killing|has died|Force stop|ActivityManager.*krul|webview.*(updat|chang)' /tmp/lc.txt|tail -25; echo ---; tail -3 /tmp/lc.txt",shell=True,capture_output=True,text=True).stdout[-6000:])
atexit.register(acaba);sh('wm size 720x1560');sh('wm density 320');sh('settings put global hide_error_dialogs 1');time.sleep(45);sh('settings put secure immersive_mode_confirmations confirmed')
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
# o app como vai ser publicado (encolhido, sem depuracao)
print(subprocess.run(['adb','install',os.environ['APK'].replace('debug/app-debug','release/app-release')],capture_output=True,text=True).stdout)
sh('logcat -c');print(sh(f'am start -W -n {K}/.MainActivity').splitlines()[-3:]);time.sleep(9);foto('r1-abre')
OK=lambda n,c,x='':print(('OK   ' if c else 'FALHOU ')+n,x)
sh('input tap 360 1010');time.sleep(5);print(sh('dumpsys activity activities | grep -m1 topResumed'));foto('r2-pede');print('pid',sh(f'pidof {K}'),sh('dumpsys activity providers com.google.android.gms | grep -A25 FontsProvider | grep -i krul | head -3'))
sh('input tap 360 794');time.sleep(8);t=sh('dumpsys activity activities | grep -m1 topResumed');OK('leitor aberto','Leitor' in t,t);foto('r3-leitor');sh('input keyevent 4');time.sleep(3);t=sh('dumpsys activity activities | grep -m1 topResumed');OK('voltou ao app','MainActivity' in t,t);foto('r4-voltou')
sh(f'am force-stop {K}');time.sleep(2);print(sh(f'am start -W -n {K}/.MainActivity'));time.sleep(8);foto('r5-reabre');sh('input tap 360 1010');time.sleep(6);foto('r6-leitor2');t=sh('dumpsys activity activities | grep -m1 topResumed');OK('abre de novo','Leitor' in t,t)
print(sh("logcat -d | grep -iE 'krul|F DEBUG|F libc|CameraService' | tail -40"))
g1=sh(f'pidof {K}');sh('su 0 am force-stop com.google.android.gms 2>/dev/null; am force-stop com.google.android.gms');time.sleep(5);g2=sh(f'pidof {K}');OK('continua vivo quando o Google reinicia',g1 and g1==g2,(g1,g2));foto('r7-vivo')
OK('sem queda na versao final',not sh('logcat -d -s AndroidRuntime:E'),sh('logcat -d -s AndroidRuntime:E')[-900:]);print(sh('run-as com.krul.tsuzuku ls 2>&1'))
