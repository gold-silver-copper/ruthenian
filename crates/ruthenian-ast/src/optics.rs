//! Poisk primjerov po priznakam slovov.
use crate::{Case, Gender, Number, Pos, RealizedText, Role, feature};
use serde::{Deserialize, Serialize};
/// Uslovija poiska; pustoj priznak dopuskajet vsje znaczenija.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TokenQuery {
    /// Padjezz.
    #[serde(with = "feature::optional")]
    pub case: Option<Case>,
    /// Czislo.
    #[serde(with = "feature::optional")]
    pub number: Option<Number>,
    /// Rod.
    #[serde(with = "feature::optional")]
    pub gender: Option<Gender>,
    /// Czastj rjeczi.
    #[serde(with = "feature::optional")]
    pub pos: Option<Pos>,
    /// Rolj.
    pub role: Option<Role>,
    /// Klitika ili polnoje slovo.
    pub is_clitic: Option<bool>,
}
/// Slovo vmjestje s jego prjedlozzenijem.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Witness {
    /// Forma slova.
    pub surface: String,
    /// Citatnaja forma.
    pub lemma: String,
    /// Putj v drjevi.
    pub ast_path: String,
    /// Prjedlozzenije.
    pub sentence: String,
    /// Padjezz.
    #[serde(with = "feature::optional")]
    pub case: Option<Case>,
    /// Czislo.
    #[serde(with = "feature::optional")]
    pub number: Option<Number>,
    /// Rolj.
    pub role: Option<Role>,
}
/// Sobirajet primjery v porjadoci tjeksta.
pub fn find_witnesses(texts: &[RealizedText], query: &TokenQuery) -> Vec<Witness> {
    let mut found = vec![];
    for text in texts {
        for t in &text.tokens {
            if query.case.is_none_or(|c| t.case == Some(c))
                && query.number.is_none_or(|n| t.number == Some(n))
                && query.gender.is_none_or(|g| t.gender == Some(g))
                && query.pos.is_none_or(|p| t.pos == p)
                && query.role.is_none_or(|r| t.role == Some(r))
                && query.is_clitic.is_none_or(|c| t.is_clitic == c)
            {
                found.push(Witness {
                    surface: t.surface.clone(),
                    lemma: t.lemma.clone(),
                    ast_path: t.ast_path.clone(),
                    sentence: text.surface.clone(),
                    case: t.case,
                    number: t.number,
                    role: t.role,
                });
            }
        }
    }
    found
}
