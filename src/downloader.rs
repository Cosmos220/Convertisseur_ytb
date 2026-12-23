use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Format {
    Mp3,
    Mp4,
}

impl Format {
    pub fn as_str(&self) -> &'static str {
        match self {
            Format::Mp3 => "mp3",
            Format::Mp4 => "mp4",
        }
    }
}

pub fn telecharger(url: &str, dossier_sortie: &Path, format: Format) -> Result<(), String> {
    let mut cmd = Command::new("yt-dlp");

    let output_template = dossier_sortie.join("%(title)s.%(ext)s");
    cmd.arg("-o").arg(output_template);
    cmd.arg("--no-playlist");

    match format {
        Format::Mp3 => {
            cmd.args([
                "-x",
                "--audio-format",
                "mp3",
                "--audio-quality",
                "0",
                "--add-metadata",
            ]);
        }
        Format::Mp4 => {
            cmd.args([
                "-f",
                "bestvideo[ext=mp4]+bestaudio[ext=m4a]/best[ext=mp4]/best",
                "--merge-output-format",
                "mp4",
            ]);
        }
    }

    cmd.arg(url);

    let status = cmd
        .status()
        .map_err(|e| format!("Impossible de lancer yt-dlp (est-il installé ?) : {e}"))?;

    if status.success() {
        Ok(())
    } else {
        Err("yt-dlp a retourné une erreur.".to_string())
    }
}

impl std::fmt::Display for Format {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
