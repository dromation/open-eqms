//! Information classification (ADR-0016; PRS-000 Section 53.4): which levels something sent
//! out may hold, and the decision whether one record may be sent.
//!
//! Security does not know where a level is kept. It is given a read-only lookup from a target
//! to its level, and the shared authorization contract and the Query Engine stay as they are.

use std::collections::BTreeSet;

use open_eqms_runtime_contracts::{
    AuthorizationDecision, AuthorizationDecisionTrace, AuthorizationEffect, AuthorizationProvider,
    AuthorizationRequest, AuthorizationTarget,
};

use crate::errors::SecurityError;
use crate::policy::SecurityEngine;

/// The action of sending a record out, which is not the permission to read it.
pub const EXPORT_ACTION: &str = "export";

/// The classification of a record. The levels are not one ladder: being allowed to see one
/// says nothing about another.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum ClassificationLevel {
    /// Nobody has classified it yet.
    NotClassified,
    /// May be published.
    Public,
    /// May be given to parties outside.
    External,
    /// Given outside only under a non-disclosure agreement.
    NdaProtected,
    /// Stays inside the organization.
    Internal,
    /// Inside, on a need to know.
    Confidential,
    /// A trade secret.
    TradeSecret,
    /// Intellectual property under restriction.
    RestrictedIp,
    /// Data about people.
    PersonalData,
}

impl ClassificationLevel {
    /// Every level, in the order they are offered.
    pub const ALL: [Self; 9] = [
        Self::NotClassified,
        Self::Public,
        Self::External,
        Self::NdaProtected,
        Self::Internal,
        Self::Confidential,
        Self::TradeSecret,
        Self::RestrictedIp,
        Self::PersonalData,
    ];

    /// The word the level is written as.
    pub const fn token(self) -> &'static str {
        match self {
            Self::NotClassified => "not_classified",
            Self::Public => "public",
            Self::External => "external",
            Self::NdaProtected => "nda_protected",
            Self::Internal => "internal",
            Self::Confidential => "confidential",
            Self::TradeSecret => "trade_secret",
            Self::RestrictedIp => "restricted_ip",
            Self::PersonalData => "personal_data",
        }
    }

    /// The level written as `token`.
    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.token() == token)
    }
}

/// Who something is made for: a named set of the levels they may be sent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Clearance {
    name: &'static str,
    levels: BTreeSet<ClassificationLevel>,
}

impl Clearance {
    /// The names a clearance can be asked for by, the widest first.
    pub const NAMES: [&'static str; 4] = ["owner", "inside", "partner", "outside"];

    /// The clearance of that name: `owner` every level; `inside` the organization without
    /// trade secrets, restricted intellectual property and personal data; `partner` what is
    /// public, external or under a non-disclosure agreement; `outside` public and external.
    pub fn named(name: &str) -> Option<Self> {
        use ClassificationLevel as Level;
        let name = Self::NAMES.into_iter().find(|known| *known == name)?;
        let levels: &[Level] = match name {
            "owner" => &Level::ALL,
            "inside" => &[
                Level::Public,
                Level::External,
                Level::NdaProtected,
                Level::Internal,
                Level::Confidential,
            ],
            "partner" => &[Level::Public, Level::External, Level::NdaProtected],
            _ => &[Level::Public, Level::External],
        };
        Some(Self {
            name,
            levels: levels.iter().copied().collect(),
        })
    }

    /// The name the clearance is asked for by.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Whether a record of this level may be sent. What nobody has classified counts as
    /// internal, so that nothing leaves because someone forgot to classify it.
    pub fn allows(&self, level: ClassificationLevel) -> bool {
        let level = match level {
            ClassificationLevel::NotClassified => ClassificationLevel::Internal,
            other => other,
        };
        self.levels.contains(&level)
    }
}

/// Where the level of a record is read from. Security only asks.
pub trait ClassificationLookup {
    /// The level of the record the target names.
    fn level_of(&self, target: &AuthorizationTarget) -> ClassificationLevel;
}

/// The Security Engine for something that is sent out: an `export` request also has to fit
/// the clearance of who it is sent to. Every other request is decided as before.
pub struct ClassifiedSecurity<'a> {
    engine: &'a SecurityEngine,
    lookup: &'a dyn ClassificationLookup,
    clearance: &'a Clearance,
}

impl<'a> ClassifiedSecurity<'a> {
    /// The engine, the levels and who it is for.
    pub fn new(
        engine: &'a SecurityEngine,
        lookup: &'a dyn ClassificationLookup,
        clearance: &'a Clearance,
    ) -> Self {
        Self {
            engine,
            lookup,
            clearance,
        }
    }
}

impl AuthorizationProvider for ClassifiedSecurity<'_> {
    type Error = SecurityError;

    fn decide(&self, request: &AuthorizationRequest) -> Result<AuthorizationDecision, Self::Error> {
        let decision = self.engine.decide_authorization(request)?;
        if decision.effect() != AuthorizationEffect::Allow
            || request.action().as_str() != EXPORT_ACTION
            || self
                .clearance
                .allows(self.lookup.level_of(request.target()))
        {
            return Ok(decision);
        }
        let trace = decision.trace();
        Ok(AuthorizationDecision::new(
            AuthorizationEffect::HiddenDeny,
            AuthorizationDecisionTrace::new(
                trace.policy_revision(),
                format!("{}:classification", trace.decision_id()),
                trace.decided_at(),
                trace.provider_id(),
                "classification",
            ),
        ))
    }
}
