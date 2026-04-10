//! Logique principale du jeu.

use crate::input::{read_trimmed_line, wait_for_enter};
use crate::player::Player;
use crate::utils::{ceil_div, circular_diff, compute_score, generate_objectives, score_base};
use log::{info, warn};
use std::io::{self, BufRead, Write};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::Duration;

/// Résultat d'un compteur après arrêt du joueur.
struct CounterResult {
    value: u32,
    miss: u32,
}

/// Lance un compteur (0→100 en boucle) et attend que le joueur appuie sur ENTRÉE.
///
/// Deux threads tournent en parallèle : un pour incrémenter, un pour afficher.
/// Retourne la valeur finale et le nombre de cycles manqués.
///
/// # Errors
/// Retourne une erreur en cas de problème de thread ou de verrou.
fn run_counter(speed: u64) -> Result<CounterResult, String> {
    let counter = Arc::new(Mutex::new(0u32));
    let miss = Arc::new(Mutex::new(0u32));
    let running = Arc::new(AtomicBool::new(true));

    // Thread d'incrémentation
    let (counter_inc, miss_inc, running_inc) =
        (Arc::clone(&counter), Arc::clone(&miss), Arc::clone(&running));
    let increment_handle = thread::spawn(move || -> Result<(), String> {
        while running_inc.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(speed));
            let mut c = counter_inc.lock().map_err(|e| e.to_string())?;
            if *c >= 100 {
                *c = 0;
                *miss_inc.lock().map_err(|e| e.to_string())? += 1;
            } else {
                *c += 1;
            }
        }
        Ok(())
    });

    // Thread d'affichage
    let (counter_disp, miss_disp, running_disp) =
        (Arc::clone(&counter), Arc::clone(&miss), Arc::clone(&running));
    let display_handle = thread::spawn(move || -> Result<(), String> {
        while running_disp.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(30));
            let c = *counter_disp.lock().map_err(|e| e.to_string())?;
            let m = *miss_disp.lock().map_err(|e| e.to_string())?;
            print!("\r  Miss = {} | Compteur = {:3}  ", m, c);
            io::stdout().flush().map_err(|e| e.to_string())?;
        }
        Ok(())
    });

    wait_for_enter().map_err(|e| e.to_string())?;
    running.store(false, Ordering::SeqCst);

    increment_handle
        .join()
        .map_err(|_| "Erreur thread incrémentation".to_string())??;
    display_handle
        .join()
        .map_err(|_| "Erreur thread affichage".to_string())??;

    let value = *counter.lock().map_err(|e| e.to_string())?;
    let miss = *miss.lock().map_err(|e| e.to_string())?;

    Ok(CounterResult { value, miss })
}

/// Applique un poison au perdant selon le choix fourni.
///
/// # Errors
/// Retourne une erreur si le choix est invalide.
pub fn apply_poison_choice(choice: &str, loser: &mut Player) -> Result<(), String> {
    match choice {
        "1" => {
            loser.speed = loser.speed.saturating_add(5);
            info!("Poison vitesse appliqué à {}.", loser.name);
            Ok(())
        }
        "2" => {
            loser.strength = loser.strength.saturating_sub(5);
            info!("Poison force appliqué à {}.", loser.name);
            Ok(())
        }
        _ => Err("Choix invalide, entrez 1 ou 2.".to_string()),
    }
}

/// Permet au gagnant de choisir un poison à appliquer au perdant.
///
/// # Errors
/// Retourne une erreur en cas d'échec de lecture stdin.
pub fn choose_poison(winner_name: &str, loser: &mut Player) -> Result<(), String> {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    choose_poison_from(winner_name, loser, &mut reader)
}

/// Permet au gagnant de choisir un poison à partir d'un lecteur fourni.
///
/// # Errors
/// Retourne une erreur en cas d'échec de lecture.
pub fn choose_poison_from<R: BufRead>(
    winner_name: &str,
    loser: &mut Player,
    reader: &mut R,
) -> Result<(), String> {
    println!(
        "{} vous devez choisir quel poison appliquer à {} :",
        winner_name, loser.name
    );
    println!("→ 1: +5 speed (joueur ralenti)");
    println!("→ 2: -5 strength");

    loop {
        print!("> ");
        io::stdout().flush().map_err(|e| e.to_string())?;

        let choice = read_trimmed_line(reader)?;
        match apply_poison_choice(&choice, loser) {
            Ok(()) => return Ok(()),
            Err(msg) => println!("{msg}"),
        }
    }
}

/// Demande à l'utilisateur s'il souhaite relancer une partie.
///
/// # Errors
/// Retourne une erreur en cas d'échec de lecture stdin.
pub fn ask_replay() -> Result<bool, String> {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    ask_replay_from(&mut reader)
}

/// Demande à l'utilisateur s'il souhaite relancer une partie à partir d'un lecteur.
///
/// # Errors
/// Retourne une erreur en cas d'échec de lecture.
pub fn ask_replay_from<R: BufRead>(reader: &mut R) -> Result<bool, String> {
    println!("\nRelancer une partie ? [Y/N]");

    loop {
        print!("> ");
        io::stdout().flush().map_err(|e| e.to_string())?;

        match read_trimmed_line(reader)?.to_lowercase().as_str() {
            "y" => return Ok(true),
            "n" => return Ok(false),
            _ => println!("Entrez Y ou N."),
        }
    }
}

/// Joue le tour complet d'un joueur pour une manche.
///
/// # Errors
/// Retourne une erreur en cas de problème d'I/O ou de thread.
pub fn play_turn(player: &Player, objectives: &[u32]) -> Result<u32, String> {
    println!(
        "\nAu tour de {} (Vitality={}, Speed={}, Strength={})",
        player.name, player.vitality, player.speed, player.strength
    );
    println!("→ Objectifs : {:?}", objectives);
    println!("→ Appuyer sur ENTREE pour démarrer le tour..");

    wait_for_enter().map_err(|e| e.to_string())?;

    let mut total_score: u32 = 0;

    for &objective in objectives {
        let result = run_counter(player.speed)?;

        let diff = circular_diff(result.value, objective);
        let base = score_base(diff);
        let score = compute_score(diff, player.strength, result.miss);

        println!(
            "\r→ Objectif {:3} : Miss = {} | Compteur = {:3} // Score = ({} + {}) / {} = {}",
            objective,
            result.miss,
            result.value,
            base,
            player.strength,
            result.miss + 1,
            score
        );

        info!(
            "{} - Objectif {} : compteur={}, miss={}, diff={}, score={}",
            player.name, objective, result.value, result.miss, diff, score
        );

        total_score += score;
    }

    let avg = ceil_div(total_score, objectives.len() as u32)?;
    println!("# Fin du tour #");
    println!("→ Score moyen {}", avg);
    Ok(avg)
}

/// Joue une manche complète entre deux joueurs.
///
/// # Errors
/// Retourne une erreur si un tour ou une saisie échoue.
pub fn play_round(
    p1: &mut Player,
    p2: &mut Player,
    round: u32,
    nb_objectives: usize,
) -> Result<(), String> {
    println!("\n## Manche {} ##", round);

    let obj1 = generate_objectives(nb_objectives)?;
    let score1 = play_turn(p1, &obj1)?;

    let obj2 = generate_objectives(nb_objectives)?;
    let score2 = play_turn(p2, &obj2)?;

    if score1 == score2 {
        println!("\nÉgalité ! Aucune perte de vitalité.");
    } else {
        let (winner_name, loser, diff): (&str, &mut Player, u32) = if score1 > score2 {
            (p1.name.as_str(), p2, score1 - score2)
        } else {
            (p2.name.as_str(), p1, score2 - score1)
        };

        println!(
            "\n{} gagne la manche. {} perd {} points de vitalité.",
            winner_name, loser.name, diff
        );
        warn!("{} perd {} points de vitalité.", loser.name, diff);

        loser.vitality -= diff as i32;

        if loser.is_alive() {
            choose_poison(winner_name, loser)?;
        }
    }

    println!("## FIN Manche {} ##", round);
    Ok(())
}

/// Lance et gère une partie complète jusqu'à élimination d'un joueur.
///
/// # Errors
/// Retourne une erreur si une manche échoue.
pub fn run_game(p1: &mut Player, p2: &mut Player, nb_objectives: usize) -> Result<(), String> {
    println!("\n##### Démarrage de la partie #####");
    let mut round = 1;

    while p1.is_alive() && p2.is_alive() {
        play_round(p1, p2, round, nb_objectives)?;
        round += 1;
    }

    println!("\n##### Partie terminée #####");
    if !p1.is_alive() {
        println!("{} a été éliminé ! {} gagne la partie !", p1.name, p2.name);
    } else {
        println!("{} a été éliminé ! {} gagne la partie !", p2.name, p1.name);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::Player;
    use std::io::Cursor;

    #[test]
    fn test_apply_poison_speed() {
        let mut p = Player::new("Bob".to_string(), 100, 50, 40).expect("Création valide");
        apply_poison_choice("1", &mut p).expect("Choix valide");
        assert_eq!(p.speed, 55);
    }

    #[test]
    fn test_apply_poison_strength() {
        let mut p = Player::new("Bob".to_string(), 100, 50, 40).expect("Création valide");
        apply_poison_choice("2", &mut p).expect("Choix valide");
        assert_eq!(p.strength, 35);
    }

    #[test]
    fn test_apply_poison_invalid() {
        let mut p = Player::new("Bob".to_string(), 100, 50, 40).expect("Création valide");
        assert!(apply_poison_choice("9", &mut p).is_err());
    }

    #[test]
    fn test_choose_poison_from() {
        let data = b"2\n";
        let mut cursor = Cursor::new(&data[..]);
        let mut p = Player::new("Bob".to_string(), 100, 50, 40).expect("Création valide");
        choose_poison_from("Alice", &mut p, &mut cursor).expect("Choix valide");
        assert_eq!(p.strength, 35);
    }

    #[test]
    fn test_ask_replay_yes() {
        let data = b"y\n";
        let mut cursor = Cursor::new(&data[..]);
        assert!(ask_replay_from(&mut cursor).expect("Lecture valide"));
    }

    #[test]
    fn test_ask_replay_no() {
        let data = b"n\n";
        let mut cursor = Cursor::new(&data[..]);
        assert!(!ask_replay_from(&mut cursor).expect("Lecture valide"));
    }

    #[test]
    fn test_ask_replay_invalid_then_yes() {
        let data = b"abc\ny\n";
        let mut cursor = Cursor::new(&data[..]);
        assert!(ask_replay_from(&mut cursor).expect("Lecture valide"));
    }
}
