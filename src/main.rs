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
}
