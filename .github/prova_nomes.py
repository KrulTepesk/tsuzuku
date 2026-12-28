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
AL={}
def alist(ids):return
for nome,L,prop in(('SERIES',SER,'P8600'),('FILMES',FIL,'P345'),('ANIMES',ANI,'P8729')):
    ok=0;print('==',nome)
    for q,en in L:
        r=acha(q,prop);k=n(q);b=next((x for x in r if k in [n(y) for y in (x['ptbr'],x['pt'],x['en'],*x['al'])]),None);b2=b or next((x for x in r if n(en) in n(x['en'])),None)
        ok+=bool(b2 and n(en) in n(b2['en']));t='';
        if nome=='SERIES':t=' | tvmaze: '+', '.join(x['show']['name'] for x in (g('https://api.tvmaze.com/search/shows',q=q) or [])[:3])
        if nome=='FILMES':t=' | cinemeta: '+', '.join(x['name'] for x in g('https://v3-cinemeta.strem.io/catalog/movie/top/search='+urllib.parse.quote(q)+'.json').get('metas',[])[:3])
        if nome=='ANIMES':
            try:t=' | anilist: '+', '.join(str(x['title']['english'] or x['title']['romaji']) for x in json.load(urllib.request.urlopen(urllib.request.Request('https://graphql.anilist.co',data=json.dumps(dict(query='query($q:String){Page(perPage:3){media(search:$q,type:ANIME){title{english romaji}}}}',variables=dict(q=q))).encode(),headers={**UA,'Content-Type':'application/json','Accept':'application/json'}),timeout=30))['data']['Page']['media'])
            except Exception as e:t=' | anilist erro '+str(e)
            time.sleep(1)
        print(f"{'ok ' if b2 and n(en) in n(b2['en']) else '-- '}{q} -> {(b2['q'],b2['ptbr'],b2['pt'],b2['en'],b2['id'],b2['saga'][:3],b2['tipo'][:2]) if b2 else [x['en'] for x in r][:4]}{t}",flush=True);time.sleep(.3)
    print('TOTAL',nome,ok,'de',len(L))
print('== SAGAS')
for t,q in(('Harry Potter','Q102438'),('John Wick','Q17353030'),('House of the Dragon',None),('Vingadores',None)):
    if q:
        e=g(W,action='wbgetentities',ids=q,props='claims|labels',languages='en',format='json')['entities'][q];print(t,e['labels'],[y['mainsnak']['datavalue']['value']['id'] for y in e['claims'].get('P179',[])])
for s in ('Q216930','Q8337','Q102438'):print(s,g(W,action='wbgetentities',ids=s,props='labels',languages='en|pt-br',format='json').get('entities',{}).get(s,{}).get('labels'))
for s in('Q216930',):
    r=g(W,action='query',list='search',srsearch=f'haswbstatement:P179={s} haswbstatement:P345',srlimit=30,srnamespace=0,format='json');print([x['title'] for x in r.get('query',{}).get('search',[])])
print('== GENERO no cinemeta')
for u in('movie/top/genre=Horror','series/top/genre=Drama'):
    m=g(f'https://v3-cinemeta.strem.io/catalog/{u}.json').get('metas',[]);print(u,len(m),json.dumps(m[0])[:900] if m else '')
print(json.dumps(g('https://v3-cinemeta.strem.io/meta/movie/tt0111161.json').get('meta',{}))[:1500])
print(json.dumps(g('https://api.tvmaze.com/lookup/shows?imdb=tt0944947'))[:300])
print('== nomes por id (SPARQL)')
s='SELECT ?id ?l ?g WHERE{VALUES ?id{"44778" "82" "43687"} ?x wdt:P8600 ?id; rdfs:label ?l. BIND(LANG(?l) AS ?g) FILTER(?g IN("pt-br","pt"))}'
print(json.dumps(g('https://query.wikidata.org/sparql',query=s,format='json'))[:900])
