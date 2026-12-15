use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

use crate::error::{DomainError, DomainResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    MultiFamily,
    #[serde(
        rename = "single-family",
        alias = "houses",
        alias = "house",
        alias = "Houses",
        alias = "House",
        alias = "single family",
        alias = "Single-Family",
        alias = "Single Family"
    )]
    SingleFamily,
    Condos,
    Land,
}

impl Category {
    pub const ALL: [Self; 4] = [
        Self::MultiFamily,
        Self::SingleFamily,
        Self::Condos,
        Self::Land,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MultiFamily => "multi-family",
            Self::SingleFamily => "single-family",
            Self::Condos => "condos",
            Self::Land => "land",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::MultiFamily => "Apartments",
            Self::SingleFamily => "Single Family",
            Self::Condos => "Condos",
            Self::Land => "Land",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "multi-family" | "multifamily" => Some(Self::MultiFamily),
            "houses" | "house" | "single-family" | "single family" => Some(Self::SingleFamily),
            "condos" | "condo" => Some(Self::Condos),
            "land" => Some(Self::Land),
            _ => None,
        }
    }

    pub fn from_str_checked(value: &str) -> DomainResult<Self> {
        Self::parse(value)
            .ok_or_else(|| DomainError::Validation(format!("Invalid property category: {value}")))
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Category {
    type Err = DomainError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::from_str_checked(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_categories() {
        assert_eq!(Category::parse("houses"), Some(Category::SingleFamily));
        assert_eq!(Category::parse("House"), Some(Category::SingleFamily));
        assert_eq!(
            Category::parse("Single Family"),
            Some(Category::SingleFamily)
        );
        assert_eq!(
            Category::parse("single-family"),
            Some(Category::SingleFamily)
        );

        assert_eq!(Category::parse("MULTI-FAMILY"), Some(Category::MultiFamily));

        assert_eq!(Category::parse("condo"), Some(Category::Condos));

        assert_eq!(Category::parse("land"), Some(Category::Land));
    }

    #[test]
    fn rejects_unknown_category() {
        assert_eq!(Category::parse("apartments"), None);
    }

    #[test]
    fn displays_category_slug() {
        assert_eq!(Category::SingleFamily.to_string(), "single-family");
        assert_eq!(
            serde_json::to_string(&Category::SingleFamily).unwrap(),
            "\"single-family\""
        );
    }

    #[test]
    fn returns_category_label() {
        assert_eq!(Category::MultiFamily.label(), "Apartments");
        assert_eq!(Category::SingleFamily.label(), "Single Family");
    }

    #[test]
    fn deserializes_new_and_legacy_single_family_values() {
        for value in [
            "single-family",
            "houses",
            "Houses",
            "house",
            "House",
            "single-family",
            "Single-Family",
            "single family",
            "Single Family",
        ] {
            assert_eq!(
                serde_json::from_str::<Category>(&format!("\"{value}\"")).unwrap(),
                Category::SingleFamily
            );
        }
    }
}
