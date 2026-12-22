use crate::sites::{self, Site};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Queued,
    Downloading,
    Converting,
    Done,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Video,
    Gif,
    Audio,
}

impl Kind {
    /// (nome na tela, valor que vai pro yt-dlp ou ffmpeg), da melhor pra mais leve.
    /// A primeira é o padrão.
    pub fn qualities(self) -> &'static [(&'static str, &'static str)] {
        match self {
            // `res` é o menor lado: 720p vale pra vídeo deitado e em pé.
            Kind::Video => &[
                ("melhor", ""),
                ("1080p", "res:1080"),
                ("720p", "res:720"),
                ("480p", "res:480"),
                ("360p", "res:360"),
            ],
            Kind::Audio => &[("320k", "320K"), ("192k", "192K"), ("128k", "128K")],
            // Filtro do ffmpeg; `min` não deixa esticar vídeo menor.
            Kind::Gif => &[
                ("original", "null"),
                ("480px", "fps=15,scale='min(480,iw)':-1:flags=lanczos"),
                ("320px", "fps=10,scale='min(320,iw)':-1:flags=lanczos"),
            ],
        }
    }
}

#[derive(Debug, Clone)]
pub struct Item {
    pub url: String,
    pub title: String,
    pub site: Site,
    pub kind: Kind,
    /// Posição em `kind.qualities()`; trocou o formato, volta pra 0.
    pub quality: usize,
    pub phase: Phase,
    pub info: VideoInfo,
    pub progress: Progress,
    pub error: Option<String>,
    /// Onde o arquivo final ficou (mp4, ou gif depois de converter).
    pub saved: Option<std::path::PathBuf>,
}

impl Item {
    pub fn quality_label(&self) -> &'static str {
        self.kind.qualities()[self.quality].0
    }

    pub fn quality_value(&self) -> &'static str {
        self.kind.qualities()[self.quality].1
    }
}

/// Dados do vídeo que o yt-dlp devolve antes de baixar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VideoInfo {
    pub channel: String,
    pub duration_secs: Option<u64>,
}

/// Estado do download da parte atual (vídeo e áudio baixam separados).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Progress {
    pub downloaded: u64,
    pub total: Option<u64>,
    /// bytes por segundo
    pub speed: Option<f64>,
    pub eta_secs: Option<u64>,
    pub audio: bool,
}

impl Progress {
    pub fn pct(&self) -> Option<f64> {
        let total = self.total.filter(|t| *t > 0)?;
        Some((self.downloaded as f64 / total as f64 * 100.0).min(100.0))
    }

    pub fn remaining(&self) -> Option<u64> {
        self.total.map(|t| t.saturating_sub(self.downloaded))
    }
}

/// Linha do histórico: o que aparece na tela e o link para baixar de novo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistEntry {
    pub label: String,
    pub url: String,
}

pub struct App {
    pub input: String,
    pub status: String,
    pub items: Vec<Item>,
    pub selected: usize,
    pub completed: usize,
    pub busy: bool,
    pub should_quit: bool,
    /// Tela do histórico no lugar da fila (tecla H).
    pub show_history: bool,
    /// Lista de qualidades aberta no item selecionado; ver `quality_menu`.
    pub quality_open: bool,
    /// Downloads concluídos, mais novo primeiro (ver downloader::record_history).
    pub history: Vec<HistEntry>,
    /// Linha marcada no histórico (↑/↓ e enter baixa de novo).
    pub history_sel: usize,
    /// Onde os downloads caem; decidido uma vez na abertura (ver downloader::downloads_dir).
    pub out_dir: std::path::PathBuf,
}

pub const STATUS_READY: &str = "pronto";
pub const STATUS_BUSY: &str = "baixando a fila";

impl Default for App {
    fn default() -> Self {
        Self {
            input: String::new(),
            status: STATUS_READY.to_string(),
            items: Vec::new(),
            selected: 0,
            completed: 0,
            busy: false,
            should_quit: false,
            show_history: false,
            quality_open: false,
            history: Vec::new(),
            history_sel: 0,
            out_dir: crate::downloader::downloads_dir(),
        }
    }
}

impl App {
    pub fn add_url(&mut self) -> Result<(), String> {
        let raw = self.input.trim().to_string();
        let Some(site) = sites::detect(&raw) else {
            return Err("link não reconhecido".to_string());
        };
        // Já baixado pode entrar de novo: é assim que se pega o mesmo vídeo em outra qualidade.
        if self
            .items
            .iter()
            .any(|i| i.url == raw && i.phase != Phase::Done)
        {
            return Err("esse link já está na fila".to_string());
        }
        self.items.push(Item {
            url: raw,
            title: "…".to_string(),
            site,
            kind: Kind::Video,
            quality: 0,
            phase: Phase::Queued,
            info: VideoInfo::default(),
            progress: Progress::default(),
            error: None,
            saved: None,
        });
        self.selected = self.items.len() - 1;
        self.input.clear();
        Ok(())
    }

    pub fn toggle_gif(&mut self) {
        self.toggle_kind(Kind::Gif);
    }

    pub fn toggle_audio(&mut self) {
        self.toggle_kind(Kind::Audio);
    }

    /// Marca o item como `kind`; apertar de novo volta pra vídeo.
    fn toggle_kind(&mut self, kind: Kind) {
        let selected = self.items.get_mut(self.selected);
        if let Some(item) = selected.filter(|i| i.phase == Phase::Queued) {
            item.kind = if item.kind == kind { Kind::Video } else { kind };
            item.quality = 0;
        }
    }

    /// Item com a lista de qualidades aberta. Some se ele começou a baixar ou se chegou texto.
    pub fn quality_menu(&self) -> Option<&Item> {
        let open = self.quality_open && !self.show_history && self.input.is_empty();
        let item = self.items.get(self.selected).filter(|_| open)?;
        (item.phase == Phase::Queued).then_some(item)
    }

    /// Próxima qualidade do item selecionado (ou a anterior), dando a volta na lista.
    pub fn cycle_quality(&mut self, forward: bool) {
        let selected = self.items.get_mut(self.selected);
        if let Some(item) = selected.filter(|i| i.phase == Phase::Queued) {
            let n = item.kind.qualities().len();
            item.quality = (item.quality + if forward { 1 } else { n - 1 }) % n;
        }
    }

    pub fn toggle_history(&mut self) {
        self.show_history = !self.show_history;
        self.history_sel = 0;
    }

    /// "2 itens · 1 baixado"; sem nada baixado, só a contagem.
    pub fn summary(&self) -> String {
        let n = self.items.len();
        let itens = format!("{n} {}", if n == 1 { "item" } else { "itens" });
        match self.completed {
            0 => itens,
            1 => format!("{itens} · 1 baixado"),
            c => format!("{itens} · {c} baixados"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn yt_url() -> String {
        "https://www.youtube.com/watch?v=abc".to_string()
    }

    fn app_with(input: &str) -> App {
        App {
            input: input.to_string(),
            ..App::default()
        }
    }

    #[test]
    fn add_url_pushes_item_and_clears_input() {
        let mut app = app_with(&yt_url());
        app.add_url().unwrap();
        assert_eq!(app.items.len(), 1);
        assert_eq!(app.items[0].site, Site::YouTube);
        assert_eq!(app.items[0].phase, Phase::Queued);
        assert_eq!(app.items[0].kind, Kind::Video);
        assert!(app.input.is_empty());
    }

    #[test]
    fn add_url_invalid_keeps_input() {
        let mut app = app_with("https://example.com");
        assert_eq!(app.add_url(), Err("link não reconhecido".to_string()));
        assert_eq!(app.input, "https://example.com");
        assert!(app.items.is_empty());
    }

    #[test]
    fn add_url_rejects_duplicate() {
        let mut app = app_with(&yt_url());
        app.add_url().unwrap();
        app.input = yt_url();
        assert_eq!(app.add_url(), Err("esse link já está na fila".to_string()));
        assert_eq!(app.items.len(), 1);
        app.items[0].phase = Phase::Done;
        app.add_url().unwrap();
        assert_eq!(app.items.len(), 2);
    }

    #[test]
    fn toggle_gif_only_when_queued() {
        let mut app = app_with(&yt_url());
        app.add_url().unwrap();
        app.toggle_gif();
        assert_eq!(app.items[0].kind, Kind::Gif);
        app.items[0].phase = Phase::Downloading;
        app.toggle_gif();
        assert_eq!(app.items[0].kind, Kind::Gif);
    }

    #[test]
    fn toggle_audio_switches_from_gif_and_back() {
        let mut app = app_with(&yt_url());
        app.add_url().unwrap();
        app.toggle_gif();
        app.toggle_audio();
        assert_eq!(app.items[0].kind, Kind::Audio);
        app.toggle_audio();
        assert_eq!(app.items[0].kind, Kind::Video);
    }

    #[test]
    fn quality_cycles_only_when_queued_and_resets_with_the_format() {
        let mut app = app_with(&yt_url());
        app.cycle_quality(true); // fila vazia não quebra
        app.add_url().unwrap();
        assert_eq!(app.items[0].quality_label(), "melhor");
        app.cycle_quality(false);
        assert_eq!(app.items[0].quality_label(), "360p");
        app.cycle_quality(true);
        assert_eq!(app.items[0].quality_label(), "melhor");
        app.cycle_quality(false);
        // mp3 tem menos opções: sem voltar pra 0 o índice estouraria.
        app.toggle_audio();
        assert_eq!(app.items[0].quality_label(), "320k");
        app.items[0].phase = Phase::Downloading;
        app.cycle_quality(true);
        assert_eq!(app.items[0].quality_label(), "320k");
    }

    #[test]
    fn quality_menu_closes_when_it_no_longer_applies() {
        let mut app = app_with(&yt_url());
        app.quality_open = true;
        assert!(app.quality_menu().is_none(), "fila vazia");
        app.add_url().unwrap();
        assert!(app.quality_menu().is_some());
        app.input = "h".into();
        assert!(app.quality_menu().is_none(), "digitando link");
        app.input.clear();
        app.items[0].phase = Phase::Downloading;
        assert!(app.quality_menu().is_none(), "já baixando");
    }

    #[test]
    fn summary_plural_and_singular() {
        let mut app = app_with(&yt_url());
        assert_eq!(app.summary(), "0 itens");
        app.add_url().unwrap();
        assert_eq!(app.summary(), "1 item");
        app.input = "https://x.com/u/status/1".to_string();
        app.add_url().unwrap();
        app.completed = 1;
        assert_eq!(app.summary(), "2 itens · 1 baixado");
        app.completed = 2;
        assert_eq!(app.summary(), "2 itens · 2 baixados");
    }

    #[test]
    fn site_labels_lowercase() {
        assert_eq!(Site::YouTube.label(), "youtube");
        assert_eq!(Site::Twitter.label(), "twitter");
        assert_eq!(Site::TikTok.label(), "tiktok");
    }
}
