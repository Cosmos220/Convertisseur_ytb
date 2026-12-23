mod deps;
mod downloader;
mod input;

use std::path::PathBuf;

fn main() {
    let missing = deps::missing_tools();
    if !missing.is_empty() {
        eprintln!("Outils introuvables : {}", missing.join(", "));
        eprintln!("Installez-les et ajoutez-les au PATH, puis relancez.");
        return;
    }

    println!("Échap pour quitter.");

    // Demandé au premier téléchargement, puis réutilisé
    let mut folder: Option<PathBuf> = None;

    loop {
        let Some(link) = input::ask_link() else {
            break;
        };

        let Some(format) = input::ask_format() else {
            break;
        };

        if folder.is_none() {
            folder = input::choose_folder();
        }
        let Some(directory) = &folder else {
            eprintln!("Aucun dossier choisi.");
            break;
        };

        println!("Dossier d'enregistrement : {}", directory.display());

        // Une erreur n'arrête pas le programme : on passe au lien suivant
        match downloader::telecharger(&link, directory, format) {
            Ok(()) => println!("Terminé !\n"),
            Err(e) => eprintln!("Erreur : {e}\n"),
        }
    }

    println!("Au revoir.");
}
