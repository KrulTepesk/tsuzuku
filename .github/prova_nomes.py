# mede a cobertura dos nomes em portugues e das sagas. so le APIs publicas
import json,time,unicodedata,urllib.request,urllib.parse
UA={'User-Agent':'Tsuzuku/0.17 (https://github.com/KrulTepesk/tsuzuku)'}
def g(u,**p):
    if p:u+=('&' if '?' in u else '?')+urllib.parse.urlencode(p)
    for i in range(3):
        try:return json.load(urllib.request.urlopen(urllib.request.Request(u,headers=UA),timeout=30))
        except Exception as e:x=e;time.sleep(2+3*i)
    print('   ERRO',u[:120],x);return {}
W='https://www.wikidata.org/w/api.php';n=lambda s:''.join(c for c in unicodedata.normalize('NFD',(s or '').lower()) if c.isalnum())
def acha(q,prop):
    r=g(W,action='query',list='search',srsearch=f'{q} haswbstatement:{prop}',srlimit=8,srnamespace=0,format='json');ids=[x['title'] for x in r.get('query',{}).get('search',[])]
    if not ids:return []
    e=g(W,action='wbgetentities',ids='|'.join(ids),props='labels|aliases|claims',languages='pt-br|pt|en',format='json').get('entities',{});o=[]
    for i in ids:
        x=e.get(i,{});l=x.get('labels',{});c=x.get('claims',{});v=lambda p:[y['mainsnak'].get('datavalue',{}).get('value') for y in c.get(p,[])]
        o.append(dict(q=i,ptbr=l.get('pt-br',{}).get('value'),pt=l.get('pt',{}).get('value'),en=l.get('en',{}).get('value'),al=[a['value'] for k in('pt-br','pt') for a in x.get('aliases',{}).get(k,[])],id=v(prop)[:1],saga=[s['id'] for s in v('P179') if s],tipo=[s['id'] for s in v('P31') if s]))
    return o
SER=[('Ruptura','Severance'),('A Casa do Dragão','House of the Dragon'),('Os Anéis de Poder','Rings of Power'),('Round 6','Squid Game'),('Pacificador','Peacemaker'),('Demolidor','Daredevil'),('Justiceiro','Punisher'),('O Conto da Aia','Handmaid'),('Orange Is the New Black','Orange'),('A Maldição da Residência Hill','Haunting of Hill'),('A Maldição da Mansão Bly','Bly Manor'),('Missa da Meia-Noite','Midnight Mass'),('Bebê Rena','Baby Reindeer'),('O Urso','Bear'),('Xógum','Shogun'),('O Problema dos 3 Corpos','3 Body'),('Wandinha','Wednesday'),('Vikings','Vikings'),('Todo Mundo Odeia o Chris','Everybody Hates Chris'),('Um Maluco no Pedaço','Fresh Prince'),('Eu, a Patroa e as Crianças','My Wife and Kids'),('Dois Homens e Meio','Two and a Half'),('Irmandade da Neve','x'),('Quem Matou Sara','Sara'),('Lupin','Lupin'),('Alice in Borderland','Alice'),('Sobrenatural','Supernatural'),('Arquivo X','X-Files'),('Diários de um Vampiro','Vampire Diaries'),('Gambito da Rainha','Gambit'),('Bom Dia, Verônica','Verônica'),('Cidade Invisível','Invisível'),('Os Simpsons','Simpsons'),('Uma Família da Pesada','Family Guy'),('Avatar: O Último Mestre do Ar','Last Airbender'),('Você','You'),('Emily em Paris','Emily'),('Os Sete Reinos','x'),('O Cavaleiro dos Sete Reinos','Seven Kingdoms'),('It: Bem-Vindos a Derry','Derry')]
FIL=[('O Poderoso Chefão','Godfather'),('Clube da Luta','Fight Club'),('Um Sonho de Liberdade','Shawshank'),('À Espera de um Milagre','Green Mile'),('Interestelar','Interstellar'),('A Origem','Inception'),('Ilha do Medo','Shutter Island'),('Bastardos Inglórios','Inglourious'),('Corra!','Get Out'),('Nós','Us'),('Homem-Aranha: Sem Volta para Casa','No Way Home'),('Vingadores: Ultimato','Endgame'),('Batman: O Cavaleiro das Trevas','Dark Knight'),('Coringa','Joker'),('Duna: Parte Dois','Dune'),('Divertida Mente 2','Inside Out'),('Moana 2','Moana'),('Como Treinar o Seu Dragão','Train Your Dragon'),('Harry Potter e a Pedra Filosofal','Philosopher'),('O Senhor dos Anéis: A Sociedade do Anel','Fellowship'),('Velozes e Furiosos','Fast'),('De Volta para o Futuro','Back to the Future'),('Jogos Vorazes','Hunger Games'),('Invocação do Mal','Conjuring'),('Um Lugar Silencioso','Quiet Place'),('Matrix','Matrix'),('Esqueceram de Mim','Home Alone'),('As Branquelas','White Chicks'),('Gente Grande','Grown Ups'),('Se Eu Fosse Você','Fosse'),('Ainda Estou Aqui','Still Here'),('Pecadores','Sinners'),('Parasita','Parasite'),('A Viagem de Chihiro','Spirited'),('Tropa de Elite','Elite')]
ANI=[('Ataque dos Titãs','Titan'),('Cavaleiros do Zodíaco','Saint Seiya'),('Caçadores de Demônios','Demon Slayer'),('Os Sete Pecados Capitais','Seven Deadly'),('Dragon Ball Super','Dragon Ball'),('Naruto','Naruto'),('Samurai X','Rurouni'),('Frieren e a Jornada para o Além','Frieren'),('Vidas ao Vento','Wind Rises'),('Diários de uma Apotecária','Apothecary')]

C='https://v3-cinemeta.strem.io'
ANI+=[('Jujutsu Kaisen','Jujutsu'),('O Jardim das Palavras','Garden of Words'),('Fullmetal Alchemist','Fullmetal'),('Meu Vizinho Totoro','Totoro'),('O Castelo Animado','Howl'),('Your Name','Your Name'),('Homem-Motosserra','Chainsaw'),('Minha Academia de Heróis','My Hero'),('Death Note','Death Note'),('Os Diários da Apotecária','Apothecary')]
IT=[]
for nome,L in(('SERIES',SER),('ANIMES',ANI)):
    ok1=ok3=0;print('==',nome)
    for q,en in L:
        m=g(f'{C}/catalog/series/top/search='+urllib.parse.quote(q)+'.json').get('metas',[]) or []
        nn=[n(x['name']) for x in m[:5]];a=bool(nn and n(en) in nn[0]);b=any(n(en) in y for y in nn[:3]);ok1+=a;ok3+=b;tv=''
        k=next((x for x in m[:3] if n(en) in n(x['name'])),None)
        if k:
            r=g('https://api.tvmaze.com/lookup/shows?imdb='+k['id']);tv=r.get('id')
            if tv:
                ak=g(f'https://api.tvmaze.com/shows/{tv}/akas') or [];br=[x['name'] for x in ak if (x.get('country') or {}).get('code')=='BR'];IT.append(str(tv));tv=f'{tv} BR={br} n={len(ak)}'
        print('1o ' if a else '3o ' if b else '-- ',q,'->',[(x['name'],x.get('releaseInfo')) for x in m[:4]],'| tvmaze',tv,flush=True);time.sleep(.35)
    print('TOTAL',nome,'primeiro',ok1,'ate terceiro',ok3,'de',len(L))
def sp(prop,ids):
    s='SELECT ?id ?l ?g ?w WHERE{VALUES ?id{'+' '.join(f'"{i}"' for i in ids)+'} ?x wdt:'+prop+' ?id. OPTIONAL{?x rdfs:label ?l FILTER(LANG(?l)="pt-br")} OPTIONAL{?a schema:about ?x; schema:isPartOf <https://pt.wikipedia.org/>; schema:name ?w}}'
    for b in g('https://query.wikidata.org/sparql',query=s,format='json').get('results',{}).get('bindings',[]):print('  ',b['id']['value'],'| pt-br:',b.get('l',{}).get('value'),'| wiki:',b.get('w',{}).get('value'))
print('== PT-BR por id, series');sp('P8600',IT)
F=[]
for q,en in FIL:
    m=g(f'{C}/catalog/movie/top/search='+urllib.parse.quote(q)+'.json').get('metas',[]);F+=[m[0]['id']] if m else []
print('== PT-BR por id, filmes');sp('P345',F)
print('== busca vazia e com lixo');print([x['name'] for x in g(f'{C}/catalog/series/top/search=xqzwv.json').get('metas',[])[:3]],[x['name'] for x in g(f'{C}/catalog/series/top/search=ca.json').get('metas',[])[:5]])
print(json.dumps(g(f'{C}/meta/series/tt11280740.json').get('meta',{}))[:900])
print('== saga por P179 e filme com varias');
for t in('tt0120737','tt4154796','tt0088763','tt1392170','tt0241527','tt0133093','tt2911666','tt0114709'):
    s='SELECT ?s ?sl ?st (COUNT(DISTINCT ?m) AS ?n) WHERE{?x wdt:P345 "'+t+'"; wdt:P179 ?s. ?s rdfs:label ?sl FILTER(LANG(?sl)="en"). OPTIONAL{?s wdt:P31 ?st} ?m wdt:P179 ?s; wdt:P31/wdt:P279* wd:Q11424; wdt:P345 ?i}GROUP BY ?s ?sl ?st'
    print(t,[(b['sl']['value'],b.get('st',{}).get('value','')[31:],b['n']['value']) for b in g('https://query.wikidata.org/sparql',query=s,format='json').get('results',{}).get('bindings',[])]);time.sleep(1)
