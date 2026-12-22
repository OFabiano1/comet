# ☄ Comet+

```
                          _        
  ___ ___  _ __ ___   ___| |_  _   
 / __/ _ \| '_ ` _ \ / _ \ __|| |_ 
| (_| (_) | | | | | |  __/ ||_   _|               -  video downloader
 \___\___/|_| |_| |_|\___|\__||_|  
```

Baixador de vídeos no terminal. Cola a URL, aperta Enter, pronto.

![início](screenshots/1-inicio.png)

## Suporta

- YouTube (`youtube.com/watch`, `youtu.be`)
- Twitter/X — vídeo **e** GIF (`.gif` real via ffmpeg)
- TikTok (`tiktok.com/@user/video/…`)
- Pinterest (`pinterest.com/pin/…`, `pin.it`): pin de vídeo
- Instagram (`instagram.com/reel/…`, `/p/…`): reel e post público com vídeo

## Uso

**Duplo clique no `comet.exe`** abre a janela: cola o link (Ctrl+V) e ele já começa
a baixar. Escolha vídeo, GIF ou MP3 e a qualidade antes de colar. Os arquivos vão para
`Downloads\Comet`.

**No terminal**, `comet` abre a versão de terminal (`comet --app` abre a janela).
Cole a URL (Ctrl+V) no campo e aperte **Enter**. Depois:

| Tecla | Ação |
|-------|------|
| `Enter` | Adiciona URL à fila |
| `D` | Baixa a fila |
| `G` | Alterna GIF no item selecionado (Twitter) |
| `M` | Alterna MP3 no item selecionado |
| `O` | Abre a pasta com o arquivo do item selecionado já marcado |
| `H` | Abre o histórico; `Enter` nele baixa de novo |
| `↑` / `↓` | Move a seleção; `↓` no fim da fila abre as qualidades |
| `→` | Abre as qualidades do item selecionado |
| `Q` / `Esc` / `Ctrl+C` | Sai |

Teclas de comando só valem com o campo de URL vazio. Para digitar a URL à
mão, cole com Ctrl+V.

GIF do Twitter: selecione o item e aperte `G` antes de `D` — o vídeo vira
`.gif` de verdade (paleta otimizada via ffmpeg), não só um mp4 renomeado.

Twitter/X e TikTok pedem cookies: o Comet usa os cookies do Chrome, Edge ou
Brave instalados na máquina (`--cookies-from-browser`). Sem isso, a
plataforma bloqueia o download.

Os vídeos caem na pasta onde o terminal está: `cd Downloads` e depois `comet`
salva em Downloads. Aberto direto na pasta do usuário, com duplo clique no exe ou
num terminal de admin (System32), vai para `%USERPROFILE%\Downloads\Comet\`. A
pasta de destino aparece ao lado de FILA. O arquivo se chama `Comet - <título>`, e
link no texto do post sai do nome. Pinterest e Instagram levam também o id do post,
porque lá o título se repete.

No primeiro uso, o Comet baixa `yt-dlp` e `ffmpeg` sozinhos para
`%LOCALAPPDATA%\comet\bin` (mostra o progresso na tela). Se `vendor\`
existir ao lado do exe, ele usa os binários de lá.

## Qualidade

Na janela, a lista fica ao lado do formato. No terminal, `↓` abre a lista no item
selecionado: as setas escolhem e `Enter` fecha.

| Formato | Opções |
|---------|--------|
| Vídeo | `melhor` (padrão), `1080p`, `720p`, `480p`, `360p` |
| MP3 | `320k` (padrão), `192k`, `128k` |
| GIF | `original` (padrão), `480px` a 15 fps, `320px` a 10 fps |

Se o site não tem a resolução escolhida, vem a mais próxima abaixo dela. A qualidade
entra no nome do arquivo (`Comet - título (720p).mp4`), então dá pra ter o mesmo vídeo
em mais de uma. Só o vídeo em `melhor` fica sem.

## Build

Requer [Rust](https://rustup.rs).

```
.\build.ps1
```

Gera `dist\comet.exe` e `dist\comet-v<versão>.zip` (versão lida do `Cargo.toml`).

## Testes

```
cargo test              # unitários
cargo test -- --ignored # download real de rede (~90 MB de vendor)
```

## Limitações

Posts que exigem login falham com a mensagem `vídeo privado ou pede login`.
O Comet não tem login por design. No Instagram e no Pinterest ele baixa só o que é
público e tem vídeo: post só de foto não baixa. GIF de Twitter/TikTok vem
como `.mp4` do site; o `G` converte para `.gif` real.

## Licença

MIT — de Axolotl BR, para a internet.

Logo: o cometa é o Twemoji ☄ ([jdecked/twemoji](https://github.com/jdecked/twemoji)) —
créditos: © Twitter, X e colaboradores, licença CC-BY 4.0.
