# ve se o MangaDex responde ao app e o que vem em cada resposta. so leitura
import json,time,urllib.request,urllib.parse,urllib.error
UA={'User-Agent':'Tsuzuku/0.19 (https://github.com/KrulTepesk/tsuzuku)','Accept':'application/json'}
def g(p,*q):
    u='https://api.mangadex.org'+p+('?'+urllib.parse.urlencode(q) if q else '');time.sleep(.4)
    try:
        r=urllib.request.urlopen(urllib.request.Request(u,headers=UA),timeout=30);b=r.read();u2=r.geturl()
        if u2!=u:print('   REDIRECIONOU',u2)
        return json.loads(b)
    except urllib.error.HTTPError as e:print('   HTTP',e.code,e.read()[:200]);return {}
    except Exception as e:print('   ERRO',type(e).__name__,str(e)[:200]);return {}
BR=[('includes[]','cover_art'),('includes[]','author'),('contentRating[]','safe'),('contentRating[]','suggestive')]
for q in('Solo Leveling','O Começo Depois do Fim','Magic Emperor','O Retorno do Discípulo','Martial Peak','Diários de uma Apotecária','Nano Machine','Guerreiro da Gloria','Ataque dos Titãs'):
    r=g('/manga',('title',q),('limit',5),('order[relevance]','desc'),*BR);print('==',q,r.get('total'))
    for m in r.get('data',[])[:3]:
        a=m['attributes'];pt=[v for t in a['altTitles'] for k,v in t.items() if k in('pt-br','pt')]
        print('  ',m['id'],a['title'],'| pt',pt[:2],'|',a['originalLanguage'],a['status'],a['year'],'last',a.get('lastChapter'),'| linguas',[l for l in a['availableTranslatedLanguages'] if l in('pt-br','en')],'| al',(a['links'] or {}).get('al'),'mal',(a['links'] or {}).get('mal'),'|',[t['attributes']['name'].get('en') for t in a['tags'] if t['attributes']['group']=='genre'][:5],'|',[x['attributes'].get('name') or x['attributes'].get('fileName') for x in m['relationships'] if x.get('attributes')],'| desc',[k for k in a['description'] if k in('pt-br','en')])
sl=None
for q in('Magic Emperor','Nano Machine','Solo Leveling'):
    r=g('/manga',('title',q),('limit',1),*BR);d=r.get('data') or []
    if not d:continue
    i=d[0]['id']
    for l in(['pt-br'],['en'],['pt-br','en']):
        c=g('/chapter',('manga',i),('limit',2),('order[chapter]','desc'),*[('translatedLanguage[]',x) for x in l]);print('CAP',q,l,c.get('total'),[(x['id'],x['attributes']['chapter'],x['attributes']['translatedLanguage'],x['attributes']['externalUrl'],x['attributes'].get('isUnavailable'),x['attributes']['pages'],x['attributes']['readableAt']) for x in c.get('data',[])])
    c=g('/chapter',('manga',i),('limit',5),('chapter','5'),('translatedLanguage[]','pt-br'),('translatedLanguage[]','en'));print('CAP5',c.get('total'),[(x['id'],x['attributes']['chapter'],x['attributes']['translatedLanguage']) for x in c.get('data',[])],c.get('errors'))
    ag=g(f'/manga/{i}/aggregate',('translatedLanguage[]','pt-br'));print('AGREGADO',str(ag)[:300])
