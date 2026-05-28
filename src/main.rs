use std::fs;
use std::io::{self, BufWriter, Write};
use std::time::Instant;
use rand::Rng;

const FILNAVN: &str = "test.txt";

fn main() {
    loop {
        println!("\n=== Rust: String Søgning ===");
        println!("1. Kør program");
        println!("2. Slet tekstfil");
        println!("3. Afslut");
        print!("Vælg: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim() {
            "1" => kør_program(),
            "2" => slet_fil(),
            "3" => {
                println!("Afslutter...");
                break;
            }
            _ => println!("Ugyldigt valg, prøv igen."),
        }
    }
}

fn kør_program() {
    if std::path::Path::new(FILNAVN).exists() {
        println!(
            "Fejl: '{}' eksisterer allerede. Slet den først med valg 2.",
            FILNAVN
        );
        return;
    }

    // --- Generering ---
    println!("\nGenererer 1.000.000 tilfældige strings...");
    let mut rng = rand::thread_rng();
    let chars: Vec<char> = "abcdefghijklmnopqrstuvwxyz".chars().collect();

    let strings: Vec<String> = (0..1_000_000)
        .map(|_| {
            let len = rng.gen_range(5..=6);
            (0..len)
                .map(|_| chars[rng.gen_range(0..chars.len())])
                .collect()
        })
        .collect();

    // --- Skriv til fil ---
    println!("Skriver til '{}'...", FILNAVN);
    let fil = fs::File::create(FILNAVN).unwrap();
    let mut writer = BufWriter::new(fil);
    for s in &strings {
        writeln!(writer, "{}", s).unwrap();
    }

    let filstørrelse = fs::metadata(FILNAVN).unwrap().len();
    let filstørrelse_mb = filstørrelse as f64 / 1_048_576.0;

    // --- Søgning ---
    println!("Søger efter 'rust'...");
    let start = Instant::now();
    let antal = strings.iter().filter(|s| s.contains("rust")).count();
    let tid = start.elapsed();

    // --- Resultater ---
    println!("\n=== Resultater ===");
    println!("Filstørrelse:       {:.2} MB", filstørrelse_mb);
    println!("Antal fund af 'rust': {}", antal);
    println!("Søgetid:            {:.3} sekunder", tid.as_secs_f64());
}

fn slet_fil() {
    if std::path::Path::new(FILNAVN).exists() {
        fs::remove_file(FILNAVN).unwrap();
        println!("'{}' er slettet.", FILNAVN);
    } else {
        println!("'{}' eksisterer ikke.", FILNAVN);
    }
}