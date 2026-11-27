//! Primeira abertura pela janela: copia o exe pra %LOCALAPPDATA%\Programs\Comet e põe
//! "Comet" no Menu Iniciar, pra achar na pesquisa do Windows.
use anyhow::{Context, Result};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn install_dir() -> Option<PathBuf> {
    Some(dirs::data_local_dir()?.join("Programs").join("Comet"))
}

fn shortcut_path() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join(r"Microsoft\Windows\Start Menu\Programs\Comet.lnk"))
}

/// Caminho entre aspas simples do PowerShell: ' vira ''.
pub fn ps_quote(p: &Path) -> String {
    format!("'{}'", p.display().to_string().replace('\'', "''"))
}

pub fn run() -> Result<()> {
    let exe = std::env::current_exe()?;
    let dir = install_dir().context("sem pasta LOCALAPPDATA")?;
    let installed = dir.join("comet.exe");
    if !exe.starts_with(&dir) {
        std::fs::create_dir_all(&dir)?;
        // Versão nova aberta de Downloads atualiza a instalada. Se a instalada estiver
        // aberta o Windows trava o arquivo: fica a antiga até a próxima vez.
        let _ = std::fs::copy(&exe, &installed);
    }
    let target = if installed.is_file() { installed } else { exe };
    let lnk = shortcut_path().context("sem pasta do Menu Iniciar")?;
    if lnk.is_file() {
        return Ok(());
    }
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut({}); $s.TargetPath={}; $s.Save()",
        ps_quote(&lnk),
        ps_quote(&target)
    );
    let status = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        // Aberto pela janela não há console: stdio herdado é inválido (os error 50).
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;
    anyhow::ensure!(status.success(), "atalho do Menu Iniciar falhou");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ps_quote_escapes_apostrophe() {
        assert_eq!(ps_quote(Path::new(r"C:\Users\D'Ávila\a.lnk")), r"'C:\Users\D''Ávila\a.lnk'");
    }
}
