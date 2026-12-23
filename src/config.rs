use crate::downloader::Format;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Derniers choix de l'utilisateur, conservés entre deux lancements.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub folder: Option<PathBuf>,
    pub format: Option<Format>,
}

fn config_path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("yt-rust").join("config.toml"))
}

/// Un fichier absent ou illisible donne une configuration vide.
pub fn load() -> Config {
    config_path()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|content| toml::from_str(&content).ok())
        .unwrap_or_default()
}

pub fn save(config: &Config) -> Result<(), String> {
    let path = config_path().ok_or("Dossier de configuration introuvable.")?;
    let content = toml::to_string(config).map_err(|e| e.to_string())?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(path, content).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_survives_a_round_trip() {
        let config = Config {
            folder: Some(PathBuf::from(r"C:\Musique")),
            format: Some(Format::Mp4),
        };

        let content = toml::to_string(&config).unwrap();

        assert_eq!(toml::from_str::<Config>(&content).unwrap(), config);
    }
}
