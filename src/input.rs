use crate::downloader::Format;
use regex::Regex;
use std::io;
use std::path::{Path, PathBuf};

pub fn ask_link() -> Option<String> {
    let re_url = Regex::new(
        r"^https?://(?:(?:www|m|music)\.)?(?:youtube\.com/(?:watch\?.*v=|shorts/|embed/|live/)|youtu\.be/)[a-zA-Z0-9_-]{11}(?:[&?].*)?$",
    )
        .unwrap();

    let mut link = String::new();

    loop {
        println!("Entrez un lien :");
        link.clear();

        let bytes_read = io::stdin().read_line(&mut link).expect("Erreur de lecture");
        if bytes_read == 0 {
            return None;
        }

        let trimmed = link.trim();
        if re_url.is_match(trimmed) {
            return Some(trimmed.to_string());
        }

        println!("Lien invalide, veuillez réessayer avec un lien d'une vidéo youtube.\n");
    }
}

pub fn ask_format() -> Option<Format> {
    let mut choice = String::new();

    loop {
        println!("\nChoisissez le format de conversion (1. mp3 ou 2. mp4) :");
        choice.clear();

        let bytes_read = io::stdin()
            .read_line(&mut choice)
            .expect("Erreur de lecture");
        if bytes_read == 0 {
            return None;
        }

        match choice.trim().to_lowercase().as_str() {
            "mp3" | "1" => return Some(Format::Mp3),
            "mp4" | "2" => return Some(Format::Mp4),
            _ => println!("Choix invalide. Tapez '1. mp3' ou '2. mp4'."),
        }
    }
}

pub fn choose_folder() -> Option<PathBuf> {
    if let Some(folder) = rfd::FileDialog::new()
        .set_title("Dossier d'enregistrement")
        .pick_folder()
    {
        match check_folder(&folder) {
            Ok(()) => return Some(folder),
            Err(message) => println!("{message}"),
        }
    }

    // Si pas de gestionnaire de fichiers natif : entrée du path à la main
    let mut input = String::new();
    loop {
        println!("Entrez le chemin du dossier :");
        input.clear();

        if io::stdin()
            .read_line(&mut input)
            .expect("Erreur de lecture")
            == 0
        {
            return None;
        }

        // Windows ajoute des guillemets avec « Copier en tant que chemin d'accès »
        let folder = PathBuf::from(input.trim().trim_matches('"'));
        match check_folder(&folder) {
            Ok(()) => return Some(folder),
            Err(message) => println!("{message}"),
        }
    }
}

fn check_folder(path: &Path) -> Result<(), String> {
    if !path.is_dir() {
        return Err("Ce dossier n'existe pas.".to_string());
    }
    // Test réel : créer un fichier temporaire, supprimé automatiquement
    tempfile::tempfile_in(path).map_err(|e| format!("Écriture impossible : {e}"))?;
    Ok(())
}
