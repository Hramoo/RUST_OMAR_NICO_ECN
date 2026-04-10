//! # Jeu de Duel en Rust
//! Etudiants sur le projet :
//! - Omar Montino
//! - Nicolas Le-Bihan
//!
//! Point d'entrée du programme.

mod args;
mod game;
mod input;
mod player;
mod utils;

use args::Args;
use clap::Parser;
use env_logger::Env;
use game::{ask_replay, run_game};
use log::info;
use player::Player;

/// Initialise les deux joueurs à partir des arguments CLI.
fn create_players(args: &Args) -> Result<(Player, Player), String> {
    let p1 = Player::new(args.name1.clone(), args.vitality, args.speed, args.strength)?;
    let p2 = Player::new(args.name2.clone(), args.vitality, args.speed, args.strength)?;
    Ok((p1, p2))
}

/// Point d'entrée du programme.
fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let args = Args::parse();

    info!("Démarrage du jeu : {} vs {}", args.name1, args.name2);

    loop {
        let (mut p1, mut p2) = match create_players(&args) {
            Ok(players) => players,
            Err(e) => {
                eprintln!("Erreur lors de la création des joueurs : {e}");
                break;
            }
        };

        if let Err(e) = run_game(&mut p1, &mut p2, args.objectifs) {
            eprintln!("Erreur durant la partie : {e}");
            break;
        }

        match ask_replay() {
            Ok(true) => info!("Nouvelle partie lancée."),
            Ok(false) => {
                println!("Merci d'avoir joué !");
                break;
            }
            Err(e) => {
                eprintln!("Erreur : {e}");
                break;
            }
        }
    }
}
