//! Fonctions utilitaires de calcul.

use log::debug;
use rand::Rng;

/// Seuils de score : (différence_max_incluse, points_attribués)
const SCORE_THRESHOLDS: &[(u32, u32)] = &[
    (0, 100),
    (5, 80),
    (10, 60),
    (20, 40),
    (40, 20),
];

/// Génère un vecteur d'objectifs aléatoires entre 0 et 100.
///
/// # Errors
/// Retourne une erreur si `count` est nul.
pub fn generate_objectives(count: usize) -> Result<Vec<u32>, String> {
    if count == 0 {
        return Err("Le nombre d'objectifs doit être supérieur à 0".to_string());
    }

    let mut rng = rand::thread_rng();
    let objectives: Vec<u32> = (0..count).map(|_| rng.gen_range(0..=100)).collect();
    debug!("Objectifs générés : {:?}", objectives);
    Ok(objectives)
}

/// Calcule la différence circulaire entre le compteur et l'objectif.
pub fn circular_diff(counter: u32, objective: u32) -> u32 {
    let direct = (counter as i32 - objective as i32).unsigned_abs();
    let circular = 101u32.saturating_sub(direct);
    direct.min(circular)
}

/// Retourne le score de base associé à une différence.
pub fn score_base(diff: u32) -> u32 {
    for &(threshold, points) in SCORE_THRESHOLDS {
        if diff <= threshold {
            return points;
        }
    }
    0
}

/// Calcule le score obtenu pour un objectif donné.
pub fn compute_score(diff: u32, strength: u32, miss: u32) -> u32 {
    let base = score_base(diff);
    (base + strength) / (miss + 1)
}

/// Effectue une division entière avec arrondi au supérieur.
///
/// # Errors
/// Retourne une erreur si `b == 0`.
pub fn ceil_div(a: u32, b: u32) -> Result<u32, String> {
    if b == 0 {
        return Err("Division par zéro".to_string());
    }
    Ok(a.div_ceil(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circular_diff_simple() {
        assert_eq!(circular_diff(80, 82), 2);
    }

    #[test]
    fn test_circular_diff_wraparound() {
        assert_eq!(circular_diff(95, 15), 21);
    }

    #[test]
    fn test_circular_diff_zero() {
        assert_eq!(circular_diff(50, 50), 0);
    }

    #[test]
    fn test_score_base_perfect() {
        assert_eq!(score_base(0), 100);
    }

    #[test]
    fn test_score_base_medium() {
        assert_eq!(score_base(15), 40);
    }

    #[test]
    fn test_score_base_far() {
        assert_eq!(score_base(50), 0);
    }

    #[test]
    fn test_compute_score_perfect() {
        assert_eq!(compute_score(0, 50, 0), 150);
    }

    #[test]
    fn test_compute_score_near() {
        assert_eq!(compute_score(3, 50, 0), 130);
    }

    #[test]
    fn test_compute_score_with_miss() {
        assert_eq!(compute_score(0, 50, 1), 75);
    }

    #[test]
    fn test_compute_score_far() {
        assert_eq!(compute_score(50, 50, 0), 50);
    }

    #[test]
    fn test_generate_objectives_count() {
        let objs = generate_objectives(5).expect("La génération devrait réussir");
        assert_eq!(objs.len(), 5);
    }

    #[test]
    fn test_generate_objectives_range() {
        let objs = generate_objectives(100).expect("La génération devrait réussir");
        assert!(objs.into_iter().all(|o| o <= 100));
    }

    #[test]
    fn test_generate_objectives_zero() {
        assert!(generate_objectives(0).is_err());
    }

    #[test]
    fn test_ceil_div() {
        assert_eq!(ceil_div(10, 3).expect("Division valide"), 4);
        assert_eq!(ceil_div(9, 3).expect("Division valide"), 3);
        assert_eq!(ceil_div(1, 2).expect("Division valide"), 1);
    }

    #[test]
    fn test_ceil_div_zero() {
        assert!(ceil_div(10, 0).is_err());
    }
}
