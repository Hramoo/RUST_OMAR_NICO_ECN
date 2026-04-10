//! Gestion des arguments en ligne de commande.

use clap::Parser;

/// Arguments de lancement du jeu de duel.
#[derive(Parser, Debug)]
#[command(author, version, about = "Mini jeu de duel en Rust")]
pub struct Args {
    /// Nom du joueur 1.
    #[arg(long, default_value = "Joueur1")]
    pub name1: String,

    /// Nom du joueur 2.
    #[arg(long, default_value = "Joueur2")]
    pub name2: String,

    /// Vitalité de départ pour chaque joueur.
    #[arg(long, default_value_t = 100)]
    pub vitality: u32,

    /// Nombre d'objectifs par tour.
    #[arg(long, default_value_t = 5)]
    pub objectifs: usize,

    /// Force de départ pour chaque joueur.
    #[arg(long, default_value_t = 50)]
    pub strength: u32,

    /// Vitesse (pas d'incrémentation en ms) de départ pour chaque joueur.
    #[arg(long, default_value_t = 50)]
    pub speed: u64,
}
