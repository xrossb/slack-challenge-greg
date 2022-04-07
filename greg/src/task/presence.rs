use serde::Deserialize;

/// Specifies whether some resource should either be present of absent.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Presence {
    /// A resource should exist, create it if needed.
    Present,
    /// A resource should not exist, remove it if needed.
    Absent,
}
