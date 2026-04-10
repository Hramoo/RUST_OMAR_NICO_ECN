//! Fonctions utilitaires pour les entrées utilisateur.

use std::io::{self, BufRead};

/// Attend que l'utilisateur appuie sur la touche ENTRÉE.
///
/// # Errors
/// Retourne une erreur en cas d'échec de lecture stdin.
pub fn wait_for_enter() -> Result<(), io::Error> {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    wait_for_enter_from(&mut reader)
}

/// Attend ENTRÉE à partir d'un lecteur fourni.
///
/// # Errors
/// Retourne une erreur si la lecture échoue.
pub fn wait_for_enter_from<R: BufRead>(reader: &mut R) -> Result<(), io::Error> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    Ok(())
}

/// Lit une ligne depuis un lecteur et supprime les espaces inutiles.
///
/// # Errors
/// Retourne une erreur si la lecture échoue.
pub fn read_trimmed_line<R: BufRead>(reader: &mut R) -> Result<String, String> {
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    Ok(line.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// Teste la lecture d'une ligne nettoyée.
    #[test]
    fn test_read_trimmed_line() {
        let data = b"  hello \n";
        let mut cursor = Cursor::new(&data[..]);
        assert_eq!(
            read_trimmed_line(&mut cursor).expect("Lecture valide"),
            "hello"
        );
    }

    /// Teste l'attente d'entrée.
    #[test]
    fn test_wait_for_enter_from() {
        let data = b"\n";
        let mut cursor = Cursor::new(&data[..]);
        assert!(wait_for_enter_from(&mut cursor).is_ok());
    }
}
