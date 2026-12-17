//! Trophy list modelling for local tracking.

use crate::core::error::{Error, Result};

/// Trophy grade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    /// Bronze trophy.
    Bronze,
    /// Silver trophy.
    Silver,
    /// Gold trophy.
    Gold,
    /// Platinum trophy.
    Platinum,
}

impl Grade {
    /// Parse a grade name, case-insensitively.
    pub fn parse(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "bronze" => Ok(Self::Bronze),
            "silver" => Ok(Self::Silver),
            "gold" => Ok(Self::Gold),
            "platinum" => Ok(Self::Platinum),
            other => Err(Error::InvalidFormat(format!("unknown trophy grade {other:?}"))),
        }
    }

    /// Points this grade contributes to a completion score.
    #[must_use]
    pub const fn points(self) -> u32 {
        match self {
            Self::Bronze => 15,
            Self::Silver => 30,
            Self::Gold => 90,
            Self::Platinum => 300,
        }
    }
}

/// One trophy in a game's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trophy {
    /// Trophy name.
    pub name: String,
    /// Trophy grade.
    pub grade: Grade,
    /// Whether the user has earned it.
    pub earned: bool,
}

/// A game's trophy list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrophyList {
    /// All trophies, earned or not.
    pub trophies: Vec<Trophy>,
}

impl TrophyList {
    /// Number of earned trophies.
    #[must_use]
    pub fn earned_count(&self) -> usize {
        self.trophies.iter().filter(|t| t.earned).count()
    }

    /// Completion percentage, `0..=100`.
    #[must_use]
    pub fn completion_percent(&self) -> u32 {
        if self.trophies.is_empty() {
            return 0;
        }
        let earned = u32::try_from(self.earned_count()).unwrap_or(u32::MAX);
        let total = u32::try_from(self.trophies.len()).unwrap_or(u32::MAX);
        earned * 100 / total
    }

    /// Points from earned trophies.
    #[must_use]
    pub fn earned_points(&self) -> u32 {
        self.trophies.iter().filter(|t| t.earned).map(|t| t.grade.points()).sum()
    }

    /// Whether the platinum (if any) has been earned.
    #[must_use]
    pub fn has_platinum(&self) -> bool {
        self.trophies.iter().any(|t| t.grade == Grade::Platinum && t.earned)
    }
}

#[cfg(test)]
mod tests {
    use super::{Grade, Trophy, TrophyList};

    #[test]
    fn completion_and_points() {
        let list = TrophyList {
            trophies: vec![
                Trophy { name: "Start".into(), grade: Grade::Bronze, earned: true },
                Trophy { name: "Half".into(), grade: Grade::Silver, earned: true },
                Trophy { name: "End".into(), grade: Grade::Gold, earned: false },
                Trophy { name: "Plat".into(), grade: Grade::Platinum, earned: false },
            ],
        };
        assert_eq!(list.completion_percent(), 50);
        assert_eq!(list.earned_points(), 45);
        assert!(!list.has_platinum());
        assert_eq!(Grade::parse("GOLD").unwrap(), Grade::Gold);
        assert!(Grade::parse("diamond").is_err());
    }
}
