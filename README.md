<img src="src-tauri/icons/icon.png" width="96" alt="">

# Tsuzuku

Sua central de animes, mangás, manhuas, séries, filmes, jogos e música, para Windows, com app para Android. Feito em Rust (Tauri 2).

**[Baixar o instalador](https://github.com/KrulTepesk/tsuzuku/releases/latest/download/Tsuzuku-Instalador.exe)**

**[Baixar o app para Android](https://github.com/KrulTepesk/tsuzuku/releases/latest/download/Tsuzuku.apk)** (Android 10 ou mais novo; precisa do Tsuzuku no PC)

Depois de instalados, as versões novas chegam pelo próprio app.

## Para quem mexe no código

- `src-tauri/src`: `db.rs` (banco e estatísticas), `tracker.rs` (contagem de música e jogo), `sync.rs` (agenda, avisos e imagens), `api.rs` (AniList, MyAnimeList, TVmaze, Steam, MangaDex, Deezer, Wikipédia), `extras.rs` (filmes, ofertas, sugestões e horas da Steam), `watch.rs` (percebe o que você vê ou lê), `reader.rs` (leitor), `quadrinho.rs` (CBZ e CBR), `livro.rs` (EPUB e TXT), `leitura.rs` (ler no celular o que está no PC), `celular.rs` (o que o celular pode ver e quem pode entrar), `local.rs` (clipes e arquivos do PC), `grava.rs` e `grava_win.rs` (gravação do jogo), `mp4.rs` (arquivo do clipe), `lol.rs` (jogadas do LoL), `lp/` (aba LoL: veio do Last Pick), `clipador.rs` (quando vira clipe), `fps.rs` (teste de quadros), `imagens.rs` (imagens da tela), `player.rs` (player de vídeo, com o mpv por baixo), `mal.rs` (envio para o MyAnimeList), `sys.rs` (Windows), `update.rs` (atualização)
- `ui`: a tela, em HTML, CSS e JS puros
- `instalador/instalador.nsi`: o instalador
- `celular/nucleo`: a conversa entre PC e celular (Rust, usada nos dois lados), `celular/ui`: as telas do celular, `celular/android`: o app Android (Kotlin)

Compilar: `cd src-tauri`, `cargo test`, `cargo build --release`.

Publicar: aumente a versão no `src-tauri/Cargo.toml`, escreva as novidades no topo do `changelog.json` e rode **Publicar versão** na aba Actions.

O app do celular é assinado com a chave do segredo `ANDROID_CHAVE` (`senha:arquivo .jks em base64`). Sem ela a publicação para antes de lançar, porque os celulares só aceitam atualização com a mesma assinatura (`celular/android/assinatura.txt`).

## Celular

Os arquivos continuam no PC. Nada deles passa por este repositório, e baixar o app não dá acesso a nada: cada celular lê um código que vale 5 minutos na tela do PC, entra com usuário e senha e ainda precisa do Permitir no PC. Cinco senhas erradas travam a entrada por 15 minutos.

A ligação é direta e criptografada de ponta a ponta, com o [iroh](https://www.iroh.computer). Quando a operadora não deixa ligar direto, os dados passam, já criptografados, por um servidor público do iroh, que não consegue ler o conteúdo. No PC, a senha fica embaralhada (Argon2id) e a chave, protegida pelo Windows. Leitura do código: [ZXing](https://github.com/zxing/zxing) (Apache 2.0).

Os arquivos CBR são abertos com o código do [UnRAR](https://www.rarlab.com/rar_add.htm), de Alexander Roshal, pela biblioteca [unrar-ng](https://github.com/ttys3/unrar.rs). Ele só lê os arquivos: não pode ser usado para criar um programa compatível com o RAR.

Os dados ficam em `%LOCALAPPDATA%\com.krul.thegaming` (até a 0.4.1 o app se chamava The Gaming, e a pasta continuou a mesma).

## League of Legends

A aba LoL usa a API oficial da Riot, com a chave de quem usa, e só lê as APIs locais do jogo. As partidas dos pros vêm da lista pública do [lolvvv](https://www.lolvvv.com) (uma página por campeão aberto, no máximo uma vez por dia); os dados de cada partida, da Riot. Ícones: Data Dragon, da Riot, e CommunityDragon. Leitura de print: Tesseract.js (Apache 2.0), em `ui/ocr`.

Tsuzuku não é endossado pela Riot Games e não reflete as visões ou opiniões da Riot Games nem de ninguém oficialmente envolvido na produção ou gestão de suas propriedades. Riot Games e todas as propriedades associadas são marcas comerciais ou registradas da Riot Games, Inc.
