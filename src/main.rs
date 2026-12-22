use regex::Regex;
use std::io;

fn main() {
    let mut link: String = String::new();
    let re_url = Regex::new(
        r"^https?://(?:www\.)?[-a-zA-Z0-9@:%._\+~#=]{1,256}\.[a-zA-Z0-9()]{1,6}\b(?:[-a-zA-Z0-9()@:%_\+.~#?&//=]*)$"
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

        println!("Lien invalide, veuillez réessayer.\n");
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
}
