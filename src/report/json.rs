//! JSON import/export for trophy lists and file summaries.

use crate::core::error::{Error, Result};
use crate::core::trophy::{Grade, Trophy, TrophyList};
use serde::{Deserialize, Serialize};

/// Serializable form of one trophy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrophyJson {
    /// Trophy name.
    pub name: String,
    /// Grade name (`bronze`, `silver`, `gold`, `platinum`).
    pub grade: String,
    /// Whether it has been earned.
    pub earned: bool,
}

/// Serializable trophy report for one title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrophyReport {
    /// Title ID the list belongs to, e.g. `CUSA12345`.
    pub title_id: String,
    /// All trophies in the list.
    pub trophies: Vec<TrophyJson>,
    /// Completion percentage, `0..=100`.
    pub completion_percent: u32,
    /// Points from earned trophies.
    pub earned_points: u32,
}

fn grade_name(grade: Grade) -> &'static str {
    match grade {
        Grade::Bronze => "bronze",
        Grade::Silver => "silver",
        Grade::Gold => "gold",
        Grade::Platinum => "platinum",
    }
}

impl TrophyReport {
    /// Build a report from a title ID and a trophy list.
    #[must_use]
    pub fn from_list(title_id: &str, list: &TrophyList) -> Self {
        Self {
            title_id: title_id.to_owned(),
            trophies: list
                .trophies
                .iter()
                .map(|trophy| TrophyJson {
                    name: trophy.name.clone(),
                    grade: grade_name(trophy.grade).to_owned(),
                    earned: trophy.earned,
                })
                .collect(),
            completion_percent: list.completion_percent(),
            earned_points: list.earned_points(),
        }
    }

    /// Convert back into a [`TrophyList`].
    pub fn to_list(&self) -> Result<TrophyList> {
        let mut trophies = Vec::with_capacity(self.trophies.len());
        for trophy in &self.trophies {
            trophies.push(Trophy {
                name: trophy.name.clone(),
                grade: Grade::parse(&trophy.grade)?,
                earned: trophy.earned,
            });
        }
        Ok(TrophyList { trophies })
    }

    /// Serialize as pretty JSON.
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string_pretty(self)
            .map_err(|err| Error::InvalidFormat(format!("json encode: {err}")))
    }

    /// Parse from JSON text.
    pub fn from_json(text: &str) -> Result<Self> {
        serde_json::from_str(text)
            .map_err(|err| Error::InvalidFormat(format!("json decode: {err}")))
    }
}

#[cfg(test)]
mod tests {
    use super::TrophyReport;
    use crate::core::trophy::{Grade, Trophy, TrophyList};

    #[test]
    fn json_round_trip() {
        let list = TrophyList {
            trophies: vec![
                Trophy { name: "Start".into(), grade: Grade::Bronze, earned: true },
                Trophy { name: "Plat".into(), grade: Grade::Platinum, earned: false },
            ],
        };
        let report = TrophyReport::from_list("CUSA12345", &list);
        assert_eq!(report.completion_percent, 50);
        let json = report.to_json().unwrap();
        assert!(json.contains("\"title_id\": \"CUSA12345\""));
        let restored = TrophyReport::from_json(&json).unwrap();
        assert_eq!(restored, report);
        assert_eq!(restored.to_list().unwrap(), list);
        assert!(TrophyReport::from_json("not json").is_err());
    }
}
