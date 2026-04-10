//! Définition et gestion des joueurs.

/// Représente un joueur avec ses caractéristiques.
#[derive(Debug, Clone)]
pub struct Player {
    /// Nom du joueur.
    pub name: String,
    /// Points de vie restants.
    pub vitality: i32,
    /// Pas d'incrémentation du compteur en millisecondes.
    pub speed: u64,
    /// Bonus de force appliqué au calcul du score.
    pub strength: u32,
}

impl Player {
    /// Crée un nouveau joueur avec les paramètres fournis.
    ///
    /// # Errors
    /// Retourne une erreur si la vitalité dépasse la capacité de `i32`.
    pub fn new(name: String, vitality: u32, speed: u64, strength: u32) -> Result<Self, String> {
        let vitality_i32 =
            i32::try_from(vitality).map_err(|_| "Vitalité trop grande pour i32".to_string())?;

        Ok(Self {
            name,
            vitality: vitality_i32,
            speed,
            strength,
        })
    }

    /// Indique si le joueur est encore en vie.
    pub fn is_alive(&self) -> bool {
        self.vitality > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Teste la création d'un joueur.
    #[test]
    fn test_player_new_and_alive() {
        let p = Player::new("Alice".to_string(), 100, 50, 50).expect("Création valide");
        assert_eq!(p.name, "Alice");
        assert!(p.is_alive());
    }

    /// Teste qu'un joueur à 0 vitalité est mort.
    #[test]
    fn test_player_dead() {
        let mut p = Player::new("Bob".to_string(), 10, 50, 50).expect("Création valide");
        p.vitality = 0;
        assert!(!p.is_alive());
    }

    /// Teste qu'un joueur à vitalité négative est mort.
    #[test]
    fn test_player_negative_vitality() {
        let mut p = Player::new("Eve".to_string(), 5, 50, 50).expect("Création valide");
        p.vitality = -3;
        assert!(!p.is_alive());
    }
}
