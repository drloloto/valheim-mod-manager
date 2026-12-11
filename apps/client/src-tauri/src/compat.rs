//! The protocol check between this app and a companion (contract: packages/companion-api). It runs before
//! anything else of a companion document is read, because a breaking change may alter the rest of it.
use crate::error::{AppError, Result};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// What this build speaks. Raised only for breaking changes; see packages/companion-api/README.md.
pub const PROTOCOL: u32 = 1;
/// The oldest companion protocol this build still understands.
pub const MIN_COMPANION_PROTOCOL: u32 = 1;
/// Sent with every request that changes the server.
pub const HEADER: &str = "X-VMM-Protocol";

/// Documents from before the check carry no number: that is protocol 1.
pub fn first() -> u32 {
    1
}

/// The side that has to be updated.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Outdated {
    Client,
    Companion,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Declared {
    #[serde(default = "first")]
    protocol: u32,
    #[serde(default = "first")]
    min_client_protocol: u32,
}

fn judge(theirs: &Declared, own: u32, min_companion: u32) -> Option<Outdated> {
    if theirs.min_client_protocol > own {
        Some(Outdated::Client)
    } else if theirs.protocol < min_companion {
        Some(Outdated::Companion)
    } else {
        None
    }
}

/// A companion document as `T`, or `AppError::Incompatible` when the two sides do not fit.
pub fn read<T: DeserializeOwned>(json: &str) -> Result<T> {
    if let Some(side) = judge(&serde_json::from_str(json)?, PROTOCOL, MIN_COMPANION_PROTOCOL) {
        return Err(AppError::Incompatible(side));
    }
    Ok(serde_json::from_str(json)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gistsync::{ReleaseFile, ServerFile};
    use crate::server::Manifest;
    use serde_json::Value;

    fn contract(file: &str) -> String {
        std::fs::read_to_string(format!("../../../packages/companion-api/{file}")).unwrap()
    }
    fn declared(protocol: u32, min_client_protocol: u32) -> Declared {
        Declared { protocol, min_client_protocol }
    }

    #[test]
    fn constants_match_the_contract() {
        let c: Value = serde_json::from_str(&contract("contract.json")).unwrap();
        assert_eq!(c["protocol"], PROTOCOL);
        assert_eq!(c["minCompanionProtocol"], MIN_COMPANION_PROTOCOL);
    }

    #[test]
    fn names_the_side_to_update() {
        assert_eq!(judge(&declared(2, 2), 2, 2), None);
        // a newer companion that still serves older clients
        assert_eq!(judge(&declared(3, 1), 2, 1), None);
        assert_eq!(judge(&declared(3, 3), 2, 1), Some(Outdated::Client));
        assert_eq!(judge(&declared(1, 1), 2, 2), Some(Outdated::Companion));
    }

    #[test]
    fn a_document_without_numbers_is_protocol_1() {
        assert!(read::<Manifest>(r#"{"mods":[]}"#).is_ok());
    }

    #[test]
    fn a_mismatch_wins_over_an_unreadable_body() {
        let newer = r#"{"protocol":99,"minClientProtocol":99,"mods":"another shape"}"#;
        assert!(matches!(read::<Manifest>(newer), Err(AppError::Incompatible(Outdated::Client))));
        assert!(matches!(read::<ServerFile>(newer), Err(AppError::Incompatible(Outdated::Client))));
    }

    #[test]
    fn reads_the_companions_fixtures() {
        let m: Manifest = read(&contract("fixtures/manifest.json")).unwrap();
        assert_eq!((m.server.name.as_str(), m.mods.len(), m.hash.as_str()), ("Example", 1, "sha256:11"));
        let s: ServerFile = read(&contract("fixtures/server.json")).unwrap();
        assert_eq!(s.manifest.unwrap().mods[0].id, "a-A");
        assert_eq!(s.configs[0].path, "a.cfg");
    }

    #[test]
    fn writes_the_release_the_contract_shows() {
        let text = contract("fixtures/release.json");
        let rel: ReleaseFile = serde_json::from_str(&text).unwrap();
        assert_eq!(serde_json::to_value(&rel).unwrap(), serde_json::from_str::<Value>(&text).unwrap());
    }
}
