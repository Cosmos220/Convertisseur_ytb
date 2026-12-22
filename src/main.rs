use regex::Regex;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

fn check_folder(path: &Path) -> Result<(), String> {
    if !path.is_dir() {
        return Err("Ce dossier n'existe pas.".to_string());
    }
    // Test réel : créer un fichier temporaire, supprimé automatiquement
    tempfile::tempfile_in(path).map_err(|e| format!("Écriture impossible : {e}"))?;
    Ok(())
}

fn choose_folder() -> Option<PathBuf> {
    if let Some(folder) = rfd::FileDialog::new()
        .set_title("Dossier d'enregistrement")
        .pick_folder()
    {
        match check_folder(&folder) {
            Ok(()) => return Some(folder),
            Err(message) => println!("{message}"),
        }
    }

    // si pas de gestionaire de fichier natif entré du path a la main
    let mut input = String::new();
    loop {
        println!("Entrez le chemin du dossier :");
        input.clear();
        if io::stdin().read_line(&mut input).expect("Erreur de lecture") == 0 {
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
fn main() {
    let mut link: String = String::new();
    let re_url = Regex::new(
        r"^https?://(?:(?:www|m|music)\.)?(?:youtube\.com/(?:watch\?.*v=|shorts/|embed/|live/)|youtu\.be/)[a-zA-Z0-9_-]{11}(?:[&?].*)?$"
    ).unwrap();

    loop {
        println!("Entrez un lien :");

        link.clear();

        let bytes_read = io::stdin().read_line(&mut link).expect("Erreur de lecture");
        if bytes_read == 0 {
            eprintln!("Entrée fermée, arrêt.");
            return;
        }

        if re_url.is_match(link.trim()) {
            break;
        }

        println!("Lien invalide, veuillez réessayer avec un lien d'une vidéo youtube.\n");
    }

    let valid_link = link.trim();

    let mut choice = String::new();

    let format = loop {
        println!("\nChoisissez le format de conversion (1. mp3 ou 2. mp4) :");
        choice.clear();
        io::stdin()
            .read_line(&mut choice)
            .expect("Erreur de lecture");

        match choice.trim().to_lowercase().as_str() {
            "mp3" | "1" => break "mp3",
            "mp4" | "2" => break "mp4",
            _ => println!("Choix invalide. Tapez '1. mp3' ou ' 2. mp4'."),
        }
    };
    println!("\nPrêt à convertir : {}", valid_link);
    println!("Format sélectionné : {}", format);

    let Some(folder) = choose_folder() else {
        eprintln!("Aucun dossier choisi, arrêt.");
        return;
    };

    println!("Dossier d'enregistrement : {}", folder.display());

    if let Err(e) = telecharger(valid_link, &folder, format) {
        eprintln!("Erreur : {e}");
    } else {
        println!("Terminé !");
    }

}

fn telecharger(url: &str, dossier_sortie: &Path, choise: &str) -> Result<(), String> {
    let mut cmd = Command::new("yt-dlp");

    let output_template = dossier_sortie.join("%(title)s.%(ext)s");
    cmd.arg("-o").arg(output_template);

    if choise == "mp3" {
        cmd.args([
            "-x",
            "--audio-format", "mp3",
            "--audio-quality", "0",
            "--add-metadata",
        ]);
    } else {
        cmd.args([
            "-f", "bestvideo[ext=mp4]+bestaudio[ext=m4a]/best[ext=mp4]/best",
            "--merge-output-format", "mp4",
        ]);
    }

    cmd.arg(url);


    let status = cmd
        .status()
        .map_err(|e| format!("Impossible de lancer yt-dlp (est-il installé ?) : {}", e))?;

    if status.success() {
        Ok(())
    } else {
        Err("yt-dlp a retourné une erreur.".to_string())
    }
}
