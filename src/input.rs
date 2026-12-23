use crate::downloader::Format;
use inquire::validator::Validation;
use inquire::{Confirm, Select, Text};
use regex::Regex;
use std::path::{Path, PathBuf};

pub fn ask_link() -> Option<String> {
    let re_url = Regex::new(
        r"^https?://(?:(?:www|m|music)\.)?(?:youtube\.com/(?:watch\?.*v=|shorts/|embed/|live/)|youtu\.be/)[a-zA-Z0-9_-]{11}(?:[&?].*)?$",
    )
    .unwrap();

    Text::new("Lien YouTube :")
        .with_validator(move |input: &str| {
            if re_url.is_match(input.trim()) {
                Ok(Validation::Valid)
            } else {
                Ok(Validation::Invalid(
                    "Lien de vidéo YouTube invalide.".into(),
                ))
            }
        })
        .prompt()
        .ok()
        .map(|link| link.trim().to_string())
}

pub fn ask_format(previous: Option<Format>) -> Option<Format> {
    let cursor = match previous {
        Some(Format::Mp4) => 1,
        _ => 0,
    };

    Select::new("Format :", vec![Format::Mp3, Format::Mp4])
        .with_starting_cursor(cursor)
        .prompt()
        .ok()
}

pub fn choose_folder(previous: Option<&Path>) -> Option<PathBuf> {
    // Le dossier mémorisé n'est proposé que s'il est toujours utilisable
    if let Some(folder) = previous
        && check_folder(folder).is_ok()
    {
        let question = format!("Utiliser le dossier {} ?", folder.display());
        if Confirm::new(&question).with_default(true).prompt().ok()? {
            return Some(folder.to_path_buf());
        }
    }

    if let Some(folder) = rfd::FileDialog::new()
        .set_title("Dossier d'enregistrement")
        .pick_folder()
    {
        match check_folder(&folder) {
            Ok(()) => return Some(folder),
            Err(message) => println!("{message}"),
        }
    }

    // Repli : saisie à la main
    Text::new("Chemin du dossier :")
        .with_validator(|input: &str| match check_folder(&to_path(input)) {
            Ok(()) => Ok(Validation::Valid),
            Err(message) => Ok(Validation::Invalid(message.into())),
        })
        .prompt()
        .ok()
        .map(|input| to_path(&input))
}

// Windows ajoute des guillemets avec « Copier en tant que chemin d'accès »
fn to_path(input: &str) -> PathBuf {
    PathBuf::from(input.trim().trim_matches('"'))
}

fn check_folder(path: &Path) -> Result<(), String> {
    if !path.is_dir() {
        return Err("Ce dossier n'existe pas.".to_string());
    }
    // Test réel : créer un fichier temporaire, supprimé automatiquement
    tempfile::tempfile_in(path).map_err(|e| format!("Écriture impossible : {e}"))?;
    Ok(())
}
