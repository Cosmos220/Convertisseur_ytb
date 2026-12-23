use indicatif::{ProgressBar, ProgressStyle};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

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

    cmd.args([
        "--quiet",
        "--progress",
        "--newline",
        "--progress-template",
        "download:progress:%(progress._percent_str)s",
    ]);

    let mut child = cmd
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Impossible de lancer yt-dlp (est-il installé ?) : {e}"))?;

    let bar = ProgressBar::new(100);
    bar.set_style(
        ProgressStyle::with_template("{msg} [{bar:40.cyan/blue}] {pos}%")
            .unwrap()
            .progress_chars("=> "),
    );
    bar.set_message("Téléchargement");

    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Some(percent) = parse_progress(&line) {
                bar.set_position(percent);
                if percent == 100 {
                    bar.set_message("Conversion");
                } else {
                    bar.set_message("Téléchargement");
                }
            }
        }
    }

    let status = child
        .wait()
        .map_err(|e| format!("yt-dlp interrompu : {e}"))?;
    bar.finish_and_clear();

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

/// Extrait le pourcentage d'une ligne « progress: 45.2% ».
fn parse_progress(line: &str) -> Option<u64> {
    let value = line.strip_prefix("progress:")?.trim().strip_suffix('%')?;
    value.parse::<f64>().ok().map(|percent| percent as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_percent_from_progress_line() {
        assert_eq!(parse_progress("progress:  45.2%"), Some(45));
        assert_eq!(parse_progress("progress:100.0%"), Some(100));
        assert_eq!(parse_progress("autre chose"), None);
    }
}
