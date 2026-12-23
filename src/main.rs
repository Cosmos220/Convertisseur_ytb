mod deps;
mod downloader;
mod input;

fn main() {
    let missing = deps::missing_tools();
    if !missing.is_empty() {
        eprintln!("Outils introuvables : {}", missing.join(", "));
        eprintln!("Installez-les et ajoutez-les au PATH, puis relancez.");
        return;
    }

    let Some(valid_link) = input::ask_link() else {
        eprintln!("Entrée fermée, arrêt.");
        return;
    };

    let Some(format) = input::ask_format() else {
        eprintln!("Entrée fermée, arrêt.");
        return;
    };

    println!("\nPrêt à convertir : {valid_link}");
    println!("Format sélectionné : {}", format.as_str());

    let Some(folder) = input::choose_folder() else {
        eprintln!("Aucun dossier choisi, arrêt.");
        return;
    };

    println!("Dossier d'enregistrement : {}", folder.display());

    if let Err(e) = downloader::telecharger(&valid_link, &folder, format) {
        eprintln!("Erreur : {e}");
    } else {
        println!("Terminé !");
    }
}
