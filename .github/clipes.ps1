# O app grava um jogo de mentira: clipe sozinho pelos avisos do LoL, clipe pelo atalho e teste de quadros por segundo.
$ErrorActionPreference = 'Stop'
$env:TG_AUTOTESTE = Join-Path $env:RUNNER_TEMP 'clipes.json'
$env:TG_DIR = Join-Path $env:RUNNER_TEMP 'dados-clipes'; $env:TG_VIDEOS = Join-Path $env:RUNNER_TEMP 'videos-clipes'
$env:TG_TESTA_FPS = Join-Path $env:RUNNER_TEMP 'vai-fps'
New-Item -ItemType Directory -Force $env:TG_VIDEOS | Out-Null
function Banco($sql) { python -c "import sqlite3,sys,json;c=sqlite3.connect(r'$env:TG_DIR\dados.db',timeout=20);r=c.execute(sys.argv[1]).fetchall();c.commit();print(json.dumps(r,ensure_ascii=True))" $sql }
function Espera($texto, $teste, $vezes = 60) { for ($i = 0; $i -lt $vezes; $i++) { if (& $teste) { Write-Host "ok: $texto"; return }; if ($p.HasExited) { throw "O app fechou sozinho (codigo $($p.ExitCode)) em: $texto" }; Start-Sleep 1 }; Get-Content "$env:TG_DIR/detalhes.json" -ErrorAction SilentlyContinue; throw "Falhou: $texto" }
$env:TG_GRAVA_TESTE = '30'
$tmp = [IO.Path]::GetTempPath(); $nvlog = "$tmp/nvfalso.log"
Push-Location prova/nvfalso; gcc -shared -O1 -o ../../nvfalso.dll nvfalso.c; Pop-Location
if (-not (Test-Path nvfalso.dll)) { throw 'O driver de mentira nao compilou' }
$env:TG_NVENC = (Resolve-Path nvfalso.dll).Path
$rel = "$env:TG_DIR/gravacao.txt"
function Conf($k) { Banco "SELECT v FROM settings WHERE k='$k'" }
function Fecha($x) { if ($x) { Stop-Process -Id $x.Id -Force -ErrorAction SilentlyContinue; Start-Sleep 1 } }
function Lol($seg, $modo) { Fecha $script:lol; $script:lol = Start-Process python -ArgumentList '.github/lol.py', $seg, $modo -PassThru -NoNewWindow }
function Jogo { Fecha $script:jogo; $script:jogo = Start-Process './League of Legends.exe' -ArgumentList 'jogo', '600' -PassThru }
function Filhos { @(Get-CimInstance Win32_Process -Filter "Name='Tsuzuku.exe'" | Where-Object { $_.CommandLine -like '*--grava*' }) }
# uma Steam com CS2 e Dota 2 instalados
$steam = Join-Path $env:RUNNER_TEMP 'SteamValve'
$cfgcs = "$steam/steamapps/common/Counter-Strike Global Offensive/game/csgo/cfg"; $cfgdota = "$steam/steamapps/common/dota 2 beta/game/dota/cfg"
New-Item -ItemType Directory -Force $cfgcs, $cfgdota, "$steam/userdata/1/config" | Out-Null
$steamantes = (Get-ItemProperty 'HKCU:\Software\Valve\Steam' -ErrorAction SilentlyContinue).SteamPath
New-Item 'HKCU:\Software\Valve\Steam' -Force | Out-Null; Set-ItemProperty 'HKCU:\Software\Valve\Steam' SteamPath ($steam -replace '\\', '/')
$p = Start-Process ./Tsuzuku.exe -ArgumentList '--bandeja' -PassThru
Espera 'cria o banco' { Test-Path "$env:TG_DIR/dados.db" }; Start-Sleep 3
Stop-Process -Id $p.Id -Force; Start-Sleep 1
# quem ja usava a gravacao antiga
Banco "INSERT OR REPLACE INTO settings(k,v) VALUES('grava','1'),('g_seg','15'),('g_talvez','0')" | Out-Null; Banco "DELETE FROM settings WHERE k='g_v'" | Out-Null
$p = Start-Process ./Tsuzuku.exe -ArgumentList '--bandeja' -PassThru
Espera 'a gravacao nova chega desligada' { (Conf 'grava') -eq '[["0"]]' -and (Conf 'g_v') -eq '[["2"]]' }
Copy-Item prova/target/release/prova.exe 'League of Legends.exe'
Jogo; Lol 900 'CLASSIC'
Banco "UPDATE settings SET v='1' WHERE k='grava'" | Out-Null
Start-Sleep 16
if ((Test-Path $rel) -or (Filhos).Count) { throw 'Gravou uma partida normal sem o teste' }; Write-Host 'ok: sem o teste, nao grava partida normal'
# a placa demora: tem de desligar e contar por que
Set-Content "$tmp/nv-lento" 'x'; Lol 900 'PRACTICETOOL'
Espera 'o freio desliga quando pesa' { (Conf 'g_teste') -like '*a placa demorou*' } 40
if ((Conf 'grava') -ne '[["0"]]') { throw 'Reprovou e continuou ligada' }
Remove-Item "$tmp/nv-lento"
# sem peso: passa e sobe a qualidade
Fecha $p
Banco "DELETE FROM settings WHERE k='g_teste'" | Out-Null; Banco "UPDATE settings SET v='1' WHERE k='grava'" | Out-Null
$p = Start-Process ./Tsuzuku.exe -ArgumentList '--bandeja' -PassThru; Start-Sleep 3
Jogo; Lol 900 'PRACTICETOOL'
Espera 'passa no teste' { (Conf 'g_teste') -like '*\"ok\":true*' } 80
Conf 'g_teste'
$f = Filhos; if ($f.Count -ne 1) { throw 'Era para ter um gravador' }
Write-Host "gravador: prioridade $($f[0].Priority), $([math]::Round($f[0].WorkingSetSize/1MB)) MB"; if ($f[0].Priority -ge 8) { throw 'A prioridade do gravador esta alta' }
pip install -q av numpy pillow 2>&1 | Out-Null
$temsom = @(Get-CimInstance Win32_SoundDevice).Count -gt 0
Copy-Item prova/target/release/prova.exe Discord.exe -Force; $disc = Start-Process ./Discord.exe -ArgumentList 'pai', '700', '600' -PassThru -WindowStyle Hidden
Lol 25 'CLASSIC'
Espera 'clipe sozinho do triple' { (Banco "SELECT nome FROM clips WHERE tipo='auto'") -like '*Triple kill de Ahri*' } 90
Add-Type 'using System;using System.Runtime.InteropServices;public static class T{[DllImport("user32.dll")]public static extern void keybd_event(byte k,byte s,uint f,UIntPtr e);}'
foreach ($e in @(0x12, 0), @(0x77, 0), @(0x77, 2), @(0x12, 2)) { [T]::keybd_event($e[0], 0, $e[1], [UIntPtr]::Zero); Start-Sleep -Milliseconds 60 }
Espera 'clipe pelo atalho Alt+F8' { (Banco "SELECT COUNT(*) FROM clips WHERE tipo='manual'") -eq '[[1]]' } 30
# a morte aos 65 s vira video numa pasta separada, sem som e sem entrar nos clipes
$cpu = { [math]::Round(((Filhos | ForEach-Object { Get-Process -Id $_.ProcessId }).CPU | Measure-Object -Sum).Sum, 2) }
$antes = & $cpu
Espera 'grava a morte' { (Banco "SELECT COUNT(*) FROM mortes WHERE champ='Ahri' AND t BETWEEN 62 AND 68") -eq '[[1]]' } 60
Write-Host "processador do gravador ate a morte: $antes s -> $(& $cpu) s"
Banco 'SELECT path, t, ini FROM mortes'; Get-Content $rel | Where-Object { $_ -like 'morte aos*' }
$mt = @(Get-ChildItem "$env:TG_VIDEOS/Tsuzuku/Mortes no LoL" -Filter *.mp4); if ($mt.Count -ne 1) { throw 'Era para ter um video da morte' }
Write-Host "video da morte: $($mt[0].Name) $([math]::Round($mt[0].Length/1KB)) KB"; python prova/ve.py $mt[0].FullName | Where-Object { $_ -notlike 'IMG*' }; if ($LASTEXITCODE) { throw 'O video da morte nao abre' }
if ((Banco "SELECT nome FROM clips WHERE tipo='auto'") -notlike '*Triple kill de Ahri aos 0:2*') { throw 'O clipe nao ganhou o minuto' }
Remove-Item -Recurse "$env:TG_VIDEOS/Tsuzuku/Mortes no LoL"
Start-Sleep 2
$ult = Get-ChildItem "$env:TG_VIDEOS/Tsuzuku" -Recurse -Filter *.mp4 | Sort-Object LastWriteTime | Select-Object -Last 1
if ($temsom) { python prova/ouve.py $ult.FullName '~Tudo=700,1318' 'Tudo sem o microfone=700,1318' 'Jogo=1318' 'Discord=700'; if ($LASTEXITCODE) { Get-Content $rel -Tail 40; throw 'O som do Discord nao entrou no clipe' }; Write-Host 'ok: o Discord entra no clipe' } else { Write-Host 'aviso: sem placa de som, nao conferi o Discord' }
Get-Process Discord -ErrorAction SilentlyContinue | Stop-Process -Force
$m = Get-CimInstance Win32_Process | Where-Object { $_.ProcessId -eq $p.Id }; Write-Host "memoria gravando: $([math]::Round($m.WorkingSetSize/1MB)) MB"
$l = Get-ChildItem $env:TG_VIDEOS -Recurse -File; $l | ForEach-Object { Write-Host "$($_.FullName) $([math]::Round($_.Length/1KB)) KB"; python prova/ve.py $_.FullName 2>$null | Where-Object { $_ -notlike 'IMG*' }; if ($LASTEXITCODE) { throw 'O clipe nao abre' } }
Banco 'SELECT tipo, nome FROM clips'
if ($l.Count -ne 2) { throw 'Eram para ser 2 clipes' }
Set-Content $env:TG_TESTA_FPS 'vai'
Espera 'conta os quadros com e sem a gravacao' { Test-Path "$env:TG_DIR/fps.json" } 110
Get-Content "$env:TG_DIR/fps.json", "$env:TG_DIR/detalhes.json"
if ((Get-Content "$env:TG_DIR/fps.json" -Raw) -notlike 'Ok*') { throw 'O teste de quadros falhou' }
# a placa nunca mais responde: o app desiste dela e continua vivo
Set-Content "$tmp/nv-trava" 'x'
Espera 'desiste da placa travada' { (Get-Content $rel -Raw) -like '*o respondeu por 8 segundos*' } 40
Remove-Item "$tmp/nv-trava"
Espera 'volta a gravar sozinho' { ((Get-Content $rel -Raw) -split 'respondeu por 8 segundos')[-1] -like '*n0 imagens*' } 50
# fechou o jogo: para de gravar e solta a memoria
Stop-Process -Id $jogo.Id -Force; Start-Sleep 12
$m = Get-CimInstance Win32_Process | Where-Object { $_.ProcessId -eq $p.Id }; Write-Host "memoria parado: $([math]::Round($m.WorkingSetSize/1MB)) MB, processador $([math]::Round($p.TotalProcessorTime.TotalSeconds, 1)) s no teste todo"
if ($p.HasExited) { throw 'O app fechou sozinho' }
if ((Filhos).Count) { throw 'O gravador ficou aberto' }
# CS2 e Dota 2: o app pos o arquivo na pasta do jogo e clipa pelos avisos dele
$gs = 'gamestate_integration_tsuzuku.cfg'
Espera 'o arquivo do CS2 esta no lugar' { Test-Path "$cfgcs/$gs" } 20
if (Test-Path "$cfgdota/gamestate_integration/$gs") { throw 'O Dota vem desligado' }
function Valve($exe, $jogo, $cfg) {
  Copy-Item prova/target/release/prova.exe $exe -Force; $script:jv = Start-Process "./$exe" -ArgumentList 'jogo', '600' -PassThru
  $script:gsi = Start-Process python -ArgumentList '.github/gsi.py', $jogo, "`"$cfg`"", '25' -PassThru -NoNewWindow
}
Valve 'cs2.exe' 'cs2' "$cfgcs/$gs"
Espera 'dois clipes do CS2' { (Banco "SELECT COUNT(*) FROM clips WHERE nome IN ('Ace, Mirage','3 abates no round, Mirage')") -eq '[[2]]' } 110
$l = @(Get-ChildItem "$env:TG_VIDEOS/Tsuzuku/Counter-Strike 2" -Filter *.mp4); if ($l.Count -ne 2) { throw 'Eram para ser 2 videos do CS2' }
$l | ForEach-Object { Write-Host "$($_.Name) $([math]::Round($_.Length/1KB)) KB"; python prova/ve.py $_.FullName | Where-Object { $_ -notlike 'IMG*' }; if ($LASTEXITCODE) { throw 'O clipe do CS2 nao abre' } }
Fecha $gsi; Fecha $jv; Start-Sleep 8
# liga o Dota como quem marca em Ajustes: ao reabrir, o arquivo aparece
Fecha $p; Banco "INSERT OR REPLACE INTO settings(k,v) VALUES('g_dota','1')" | Out-Null
$p = Start-Process ./Tsuzuku.exe -ArgumentList '--bandeja' -PassThru
Espera 'o arquivo do Dota aparece' { Test-Path "$cfgdota/gamestate_integration/$gs" } 30
Valve 'dota2.exe' 'dota' "$cfgdota/gamestate_integration/$gs"
Espera 'dois clipes do Dota' { (Banco "SELECT COUNT(*) FROM clips WHERE nome LIKE '%de Crystal Maiden'") -eq '[[2]]' } 130
Banco "SELECT nome FROM clips WHERE nome LIKE '%de Crystal Maiden'"
Fecha $gsi; Fecha $jv
# desligou a gravacao: os arquivos saem
Fecha $p; Banco "UPDATE settings SET v='0' WHERE k='grava'" | Out-Null
$p = Start-Process ./Tsuzuku.exe -ArgumentList '--bandeja' -PassThru
Espera 'os arquivos saem das pastas dos jogos' { -not (Test-Path "$cfgcs/$gs") -and -not (Test-Path "$cfgdota/gamestate_integration/$gs") } 30
if ($steamantes) { Set-ItemProperty 'HKCU:\Software\Valve\Steam' SteamPath $steamantes }
Get-Content $rel | Where-Object { $_ -notmatch 'n[01] imagens' }; Get-Content $rel -Tail 3
Get-Content $nvlog; if ((Get-Content $nvlog -Raw) -like '*ERRADO*') { throw 'O app falou errado com o driver' }
$lol, $p | Stop-Process -Force -ErrorAction SilentlyContinue
Remove-Item Env:TG_VIDEOS, Env:TG_TESTA_FPS, Env:TG_NVENC, Env:TG_GRAVA_TESTE
