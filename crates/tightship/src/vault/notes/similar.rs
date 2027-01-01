//! How alike two notes are: the Jaccard index of their titles' character trigrams.

use std::collections::HashSet;

use crate::vault::notes::note::Note;

/// The similarity from which `vault new` stops before writing a note.
pub(in crate::vault) const NEW_THRESHOLD: f64 = 0.40;
/// The similarity from which `vault lint` reports two notes as likely duplicates.
pub(in crate::vault) const LINT_THRESHOLD: f64 = 0.50;

/// The title's trigrams: lowercase, every run of other characters than letters and digits made one
/// space, and a space at each end, so that a word's first and last letters count too.
pub(in crate::vault) fn trigrams(title: &str) -> HashSet<[char; 3]> {
    let mut folded = vec![' '];
    for character in title.to_lowercase().chars() {
        let character = if character.is_alphanumeric() {
            character
        } else {
            ' '
        };
        if !(character == ' ' && folded.last() == Some(&' ')) {
            folded.push(character);
        }
    }
    if folded.last() != Some(&' ') {
        folded.push(' ');
    }
    folded
        .windows(3)
        .map(|window| [window[0], window[1], window[2]])
        .collect()
}

/// The share of trigrams the two sets hold in common, from 0 to 1.
pub(in crate::vault) fn jaccard(left: &HashSet<[char; 3]>, right: &HashSet<[char; 3]>) -> f64 {
    let union = left.union(right).count();
    if union == 0 {
        return 0.0;
    }
    left.intersection(right).count() as f64 / union as f64
}

/// The notes in reach of the scope whose title is at least `threshold` alike, most alike first.
pub(in crate::vault) fn to_title<'notes>(
    title: &str,
    scope: &str,
    notes: &'notes [Note],
    threshold: f64,
) -> Vec<&'notes Note> {
    let wanted = trigrams(title);
    let mut alike: Vec<(f64, &Note)> = notes
        .iter()
        .filter(|note| note.is_in_reach(scope))
        .map(|note| (jaccard(&wanted, &trigrams(&note.title())), note))
        .filter(|(similarity, _)| *similarity >= threshold)
        .collect();
    alike.sort_by(|left, right| right.0.total_cmp(&left.0));
    alike.into_iter().map(|(_, note)| note).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reworded_title_stays_alike_and_another_fact_does_not() {
        let cited = trigrams("Documento SEI se cita por index, nunca por página");
        let reworded = trigrams("Citar documento SEI pelo index, nunca por página");
        let other = trigrams("Painel do TCE: pendência é só da página pública");

        assert!(jaccard(&cited, &reworded) >= LINT_THRESHOLD);
        assert!(jaccard(&cited, &other) < NEW_THRESHOLD);
        assert!((jaccard(&cited, &cited) - 1.0).abs() < f64::EPSILON);
        assert!(jaccard(&trigrams(""), &trigrams("")).abs() < f64::EPSILON);
    }
}
