# CS2 ou Dota 2 de mentira: le o arquivo que o app pos na pasta do jogo e manda os mesmos avisos que o jogo mandaria.
# python3 gsi.py cs2|dota ARQUIVO.cfg [segundos antes da jogada]
import sys,re,json,time,urllib.request
J,A=sys.argv[1:3];E=float(sys.argv[3]) if len(sys.argv)>3 else 12
t=open(A,encoding='utf-8').read();U=re.search(r'"uri"\s+"([^"]+)"',t)[1];S=re.search(r'"token"\s+"([^"]+)"',t)[1]
def manda(v,senha=S):
    r=urllib.request.Request(U,data=json.dumps({**v,'auth':{'token':senha}}).encode(),headers={'Content-Type':'application/json'})
    try:return urllib.request.urlopen(r,timeout=3).status
    except urllib.error.HTTPError as e:return e.code
def cs(rnd,fase,k,vida=100,eu='7',mapa='live'):return dict(provider=dict(name='Counter-Strike: Global Offensive',appid=730,steamid='7'),map=dict(mode='competitive',name='de_mirage',phase=mapa,round=rnd),round=dict(phase=fase),player=dict(steamid=eu,name='Krul',team='CT',activity='playing',state=dict(health=vida,round_kills=k)))
def dota(k,a,gs='DOTA_GAMERULES_STATE_GAME_IN_PROGRESS'):return dict(provider=dict(name='Dota 2',appid=570),map=dict(matchid='99',game_state=gs,clock_time=600),player=dict(steamid='7',activity='playing',kills=k,deaths=1,assists=a),hero=dict(name='npc_dota_hero_crystal_maiden',alive=True))
print('senha errada',manda(cs(1,'live',5) if J=='cs2' else dota(9,9),'outra'),flush=True)
if J=='cs2':
    print('certo',manda(cs(3,'freezetime',0)),flush=True);time.sleep(E)
    for k,p in((1,3),(2,2),(3,4)):manda(cs(3,'live',k));time.sleep(p)
    manda(cs(3,'live',3,0));time.sleep(1);manda(cs(3,'live',4,90,'8'));print('morri com 3',flush=True);time.sleep(6)
    manda(cs(4,'freezetime',0));time.sleep(2)
    for k in range(1,6):manda(cs(4,'live',k));time.sleep(1.5)
    manda(cs(5,'over',5));time.sleep(6);manda(cs(5,'freezetime',0))
else:
    print('certo',manda(dota(3,5)),flush=True);time.sleep(E)
    for k,a,p in((4,5,3),(4,6,3),(4,7,3),(4,8,13),(5,8,5),(6,8,14)):manda(dota(k,a));time.sleep(p)
for _ in range(400):time.sleep(5);manda(cs(5,'live',0) if J=='cs2' else dota(6,8))
