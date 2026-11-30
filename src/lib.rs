//! SigmaOS Atomic Root
//!
//! Immutable root filesystem management with A/B boot slots.
//! Provides atomic switch-root semantics: the inactive slot is updated,
//! then the active pointer is flipped in one atomic rename. On failure,
//! the system boots from the previous slot automatically.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

/// Boot slot label — A or B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlotLabel {
    A,
    B,
}

impl SlotLabel {
    /// Return the other slot.
    pub fn other(&self) -> SlotLabel {
        match self {
            SlotLabel::A => SlotLabel::B,
            SlotLabel::B => SlotLabel::A,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            SlotLabel::A => "A",
            SlotLabel::B => "B",
        }
    }
}

/// A root filesystem slot specification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RootSpec {
    pub slot: SlotLabel,
    /// Expected SHA-256 hash of the root image (hex-encoded).
    pub hash: String,
    /// Path to the root image or directory.
    pub path: PathBuf,
}

/// Tracks both slots and which is currently active.
#[derive(Debug, Serialize, Deserialize)]
pub struct SlotManager {
    slot_a: Option<RootSpec>,
    slot_b: Option<RootSpec>,
    active: SlotLabel,
}

#[derive(Debug, Error, PartialEq)]
pub enum SlotError {
    #[error("slot {0} is not populated")]
    SlotEmpty(String),
    #[error("attempted to switch to already-active slot {0}")]
    AlreadyActive(String),
    #[error("hash mismatch: expected {expected}, got {actual}")]
    HashMismatch { expected: String, actual: String },
    #[error("slot {0} already populated — use update_slot to replace")]
    SlotAlreadyPopulated(String),
}

impl SlotManager {
    /// Create a new slot manager with slot A active and both slots empty.
    pub fn new() -> Self {
        Self {
            slot_a: None,
            slot_b: None,
            active: SlotLabel::A,
        }
    }

    /// Return the currently active slot label.
    pub fn active_slot(&self) -> SlotLabel {
        self.active
    }

    /// Return the inactive slot label.
    pub fn inactive_slot(&self) -> SlotLabel {
        self.active.other()
    }

    /// Populate a slot with a root spec.
    pub fn register_slot(&mut self, spec: RootSpec) -> Result<(), SlotError> {
        match spec.slot {
            SlotLabel::A => {
                if self.slot_a.is_some() {
                    return Err(SlotError::SlotAlreadyPopulated("A".to_string()));
                }
                self.slot_a = Some(spec);
            }
            SlotLabel::B => {
                if self.slot_b.is_some() {
                    return Err(SlotError::SlotAlreadyPopulated("B".to_string()));
                }
                self.slot_b = Some(spec);
            }
        }
        Ok(())
    }

    /// Replace a slot's spec (update path/hash after a generation update).
    pub fn update_slot(&mut self, spec: RootSpec) {
        match spec.slot {
            SlotLabel::A => self.slot_a = Some(spec),
            SlotLabel::B => self.slot_b = Some(spec),
        }
    }

    /// Atomically switch the active root to the other slot.
    /// Verifies the target slot is populated.
    pub fn atomic_switch_root(&mut self) -> Result<SlotLabel, SlotError> {
        let target = self.inactive_slot();
        self.spec_for(target)?; // ensure it's populated
        if target == self.active {
            return Err(SlotError::AlreadyActive(target.as_str().to_string()));
        }
        self.active = target;
        Ok(self.active)
    }

    /// Return the spec for a slot, or SlotEmpty if not populated.
    pub fn spec_for(&self, slot: SlotLabel) -> Result<&RootSpec, SlotError> {
        match slot {
            SlotLabel::A => self
                .slot_a
                .as_ref()
                .ok_or(SlotError::SlotEmpty("A".to_string())),
            SlotLabel::B => self
                .slot_b
                .as_ref()
                .ok_or(SlotError::SlotEmpty("B".to_string())),
        }
    }

    /// Verify a slot's recorded SHA-256 hash matches `actual_hash`.
    pub fn verify_slot_hash(&self, slot: SlotLabel, actual_hash: &str) -> Result<(), SlotError> {
        let spec = self.spec_for(slot)?;
        if spec.hash != actual_hash {
            return Err(SlotError::HashMismatch {
                expected: spec.hash.clone(),
                actual: actual_hash.to_string(),
            });
        }
        Ok(())
    }
}

impl Default for SlotManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_spec(slot: SlotLabel, hash: &str) -> RootSpec {
        RootSpec {
            slot,
            hash: hash.to_string(),
            path: PathBuf::from(format!("/sigma/root/{}", slot.as_str())),
        }
    }

    // Arrange: new manager
    // Act: check active/inactive slots
    // Assert: A is active, B is inactive
    #[test]
    fn test_new_manager_active_slot_is_a_aaa() {
        let mgr = SlotManager::new();
        assert_eq!(mgr.active_slot(), SlotLabel::A);
        assert_eq!(mgr.inactive_slot(), SlotLabel::B);
    }

    // Arrange: manager with A registered, B registered
    // Act: atomic_switch_root
    // Assert: active becomes B
    #[test]
    fn test_atomic_switch_root_flips_active_slot_aaa() {
        let mut mgr = SlotManager::new();
        mgr.register_slot(make_spec(SlotLabel::A, "aaa111"))
            .unwrap();
        mgr.register_slot(make_spec(SlotLabel::B, "bbb222"))
            .unwrap();
        let new_active = mgr.atomic_switch_root().unwrap();
        assert_eq!(new_active, SlotLabel::B);
        assert_eq!(mgr.active_slot(), SlotLabel::B);
    }

    // Arrange: manager with only slot A registered
    // Act: atomic_switch_root (B is empty)
    // Assert: SlotEmpty error for B
    #[test]
    fn test_switch_to_empty_slot_returns_error_aaa() {
        let mut mgr = SlotManager::new();
        mgr.register_slot(make_spec(SlotLabel::A, "aaa111"))
            .unwrap();
        let err = mgr.atomic_switch_root().unwrap_err();
        assert_eq!(err, SlotError::SlotEmpty("B".to_string()));
    }

    // Arrange: manager, register A twice
    // Act: second register_slot(A)
    // Assert: SlotAlreadyPopulated error
    #[test]
    fn test_duplicate_slot_registration_rejected_aaa() {
        let mut mgr = SlotManager::new();
        mgr.register_slot(make_spec(SlotLabel::A, "aaa")).unwrap();
        let err = mgr
            .register_slot(make_spec(SlotLabel::A, "bbb"))
            .unwrap_err();
        assert_eq!(err, SlotError::SlotAlreadyPopulated("A".to_string()));
    }

    // Arrange: manager, populate both, switch to B
    // Act: update_slot B with new hash, check spec
    // Assert: spec reflects new hash
    #[test]
    fn test_update_slot_replaces_spec_aaa() {
        let mut mgr = SlotManager::new();
        mgr.register_slot(make_spec(SlotLabel::A, "aaa")).unwrap();
        mgr.register_slot(make_spec(SlotLabel::B, "bbb")).unwrap();
        mgr.update_slot(make_spec(SlotLabel::B, "new-hash-999"));
        let spec = mgr.spec_for(SlotLabel::B).unwrap();
        assert_eq!(spec.hash, "new-hash-999");
    }

    // Arrange: manager with other()
    // Act: SlotLabel::A.other(), SlotLabel::B.other()
    // Assert: round-trips correctly
    #[test]
    fn test_slot_label_other_round_trip_aaa() {
        assert_eq!(SlotLabel::A.other(), SlotLabel::B);
        assert_eq!(SlotLabel::B.other(), SlotLabel::A);
        assert_eq!(SlotLabel::A.other().other(), SlotLabel::A);
    }

    // Arrange: manager with slot A registered (hash = "deadbeef01")
    // Act: verify_slot_hash with matching hash
    // Assert: returns Ok(())
    #[test]
    fn test_verify_slot_hash_matching_returns_ok_aaa() {
        let mut mgr = SlotManager::new();
        mgr.register_slot(make_spec(SlotLabel::A, "deadbeef01"))
            .unwrap();
        let result = mgr.verify_slot_hash(SlotLabel::A, "deadbeef01");
        assert!(result.is_ok());
    }

    // Arrange: manager with slot A registered (hash = "deadbeef01")
    // Act: verify_slot_hash with wrong hash "cafebabe99"
    // Assert: returns Err(HashMismatch { expected: "deadbeef01", actual: "cafebabe99" })
    #[test]
    fn test_verify_slot_hash_mismatch_returns_error_aaa() {
        let mut mgr = SlotManager::new();
        mgr.register_slot(make_spec(SlotLabel::A, "deadbeef01"))
            .unwrap();
        let err = mgr
            .verify_slot_hash(SlotLabel::A, "cafebabe99")
            .unwrap_err();
        assert!(matches!(
            err,
            SlotError::HashMismatch { expected, actual }
            if expected == "deadbeef01" && actual == "cafebabe99"
        ));
    }
}
