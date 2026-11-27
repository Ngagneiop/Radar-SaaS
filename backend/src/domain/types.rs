use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// Strongly-typed Niche identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NicheId(pub Uuid);

impl NicheId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for NicheId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for NicheId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Strongly-typed Organization identifier (used for tenant isolation / anti-IDOR).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OrgId(pub Uuid);

impl OrgId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for OrgId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for OrgId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Strongly-typed User identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UserId(pub Uuid);

impl UserId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl Default for UserId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Opportunity score strictly bounded in `0..=100`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct OpportunityScore(u8);

impl OpportunityScore {
    pub fn new(value: u8) -> Result<Self, &'static str> {
        if value <= 100 {
            Ok(Self(value))
        } else {
            Err("opportunity score must be between 0 and 100")
        }
    }

    pub fn clamped(value: f64) -> Self {
        let rounded = value.round().clamp(0.0, 100.0) as u8;
        Self(rounded)
    }

    pub fn value(self) -> u8 {
        self.0
    }
}

impl TryFrom<u8> for OpportunityScore {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<OpportunityScore> for u8 {
    fn from(score: OpportunityScore) -> Self {
        score.0
    }
}

/// Supported dynamic analysis time horizons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TimeHorizon {
    #[serde(rename = "90d")]
    #[default]
    Days90,
    #[serde(rename = "180d")]
    Days180,
    #[serde(rename = "365d")]
    Days365,
}

impl TimeHorizon {
    /// Number of monthly data points corresponding to this horizon.
    pub fn months(self) -> usize {
        match self {
            Self::Days90 => 3,
            Self::Days180 => 6,
            Self::Days365 => 12,
        }
    }

    pub fn label_fr(self) -> &'static str {
        match self {
            Self::Days90 => "90 Jours (90d)",
            Self::Days180 => "180 Jours (180d)",
            Self::Days365 => "365 Jours (365d)",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Days90 => "90d",
            Self::Days180 => "180d",
            Self::Days365 => "365d",
        }
    }
}

/// Niche classification status derived dynamically from score and growth on the selected horizon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NicheStatus {
    Breakout,
    Trending,
    Declining,
}

impl NicheStatus {
    pub fn label_fr(self) -> &'static str {
        match self {
            Self::Breakout => "Va cartonner (Breakout)",
            Self::Trending => "En tendance (Trending)",
            Self::Declining => "Flop / Sature (Declining)",
        }
    }
}

/// RBAC role within an organization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Owner,
    Analyst,
    Viewer,
}

impl UserRole {
    pub fn can_write(self) -> bool {
        matches!(self, Self::Owner | Self::Analyst)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Analyst => "analyst",
            Self::Viewer => "viewer",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "owner" => Some(Self::Owner),
            "analyst" => Some(Self::Analyst),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }
}

/// Competition intensity level for geographic analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompetitionLevel {
    Low,
    Medium,
    High,
}

impl CompetitionLevel {
    pub fn label_fr(self) -> &'static str {
        match self {
            Self::Low => "Faible",
            Self::Medium => "Moyen",
            Self::High => "Eleve",
        }
    }
}

// ============================================================================
// Incoming DTOs — ALL strictly enforce `#[serde(deny_unknown_fields)]`
// ============================================================================

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct RegisterRequest {
    #[validate(email)]
    #[validate(length(min = 5, max = 160))]
    pub email: String,
    #[validate(length(min = 10, max = 128))]
    pub password: String,
    #[validate(length(min = 2, max = 100))]
    pub full_name: String,
    #[validate(length(min = 2, max = 100))]
    pub organization_name: String,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    #[validate(email)]
    #[validate(length(min = 5, max = 160))]
    pub email: String,
    #[validate(length(min = 1, max = 128))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct ListNichesQuery {
    #[serde(default)]
    pub horizon: TimeHorizon,
    pub status: Option<NicheStatus>,
    #[validate(length(max = 80))]
    pub category: Option<String>,
    #[validate(length(max = 100))]
    pub search: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HorizonQuery {
    #[serde(default)]
    pub horizon: TimeHorizon,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct CreateNicheRequest {
    #[validate(length(min = 3, max = 120))]
    pub name: String,
    #[validate(length(min = 2, max = 60))]
    pub category: String,
    #[validate(length(min = 10, max = 220))]
    pub tagline: String,
    #[validate(length(min = 20, max = 2000))]
    pub description: String,
    #[validate(length(min = 4, max = 160))]
    pub target_persona: String,
    #[validate(range(min = 0, max = 100))]
    pub competition_weakness_score: u8,
    #[validate(range(min = 0, max = 100))]
    pub willingness_to_pay_score: u8,
    #[validate(range(min = 0, max = 100))]
    pub retention_score: u8,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct UpdateNicheRequest {
    #[validate(length(min = 3, max = 120))]
    pub name: Option<String>,
    #[validate(length(min = 10, max = 220))]
    pub tagline: Option<String>,
    #[validate(length(min = 20, max = 2000))]
    pub description: Option<String>,
    #[validate(range(min = 0, max = 100))]
    pub competition_weakness_score: Option<u8>,
    #[validate(range(min = 0, max = 100))]
    pub willingness_to_pay_score: Option<u8>,
    #[validate(range(min = 0, max = 100))]
    pub retention_score: Option<u8>,
}
