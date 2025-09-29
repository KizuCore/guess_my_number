use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("🎲 Guess My Number (1..=100)");

    // Génère un nombre entre 1 et 100
    let secret = rand::rng().random_range(1..=100);

    loop {
        println!("Entrez votre proposition :");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Erreur lecture");

        // Nettoie et tente de parser l'entrée utilisateur
        let guess: u32 = match input.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Entrez un nombre valide.");
                continue;
            }
        };

        match guess.cmp(&secret) {
            Ordering::Less => println!("C'est plus grand !"),
            Ordering::Greater => println!("C'est plus petit !"),
            Ordering::Equal => {
                println!("Bravo ! Le nombre était {secret}.");
                break;
            }
        }
    }
}
