// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-screen-recording: screen recording component model.
//!
//! Real implementation: recordings, events, validation, deterministic storage.
//! Replaces the placeholder stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recording {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub subject: String,
    pub detail: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScreenRecordingError {
    EmptyRecordingName,
    DuplicateRecording(String),
    EmptyEventSubject,
}

impl fmt::Display for ScreenRecordingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRecordingName => write!(f, "recording name must not be empty"),
            Self::DuplicateRecording(id) => write!(f, "duplicate recording {:?}", id),
            Self::EmptyEventSubject => write!(f, "event subject must not be empty"),
        }
    }
}

impl std::error::Error for ScreenRecordingError {}

pub struct ScreenRecording {
    pub name: String,
    recordings: BTreeMap<String, Recording>,
    events: BTreeMap<String, Event>,
}

impl ScreenRecording {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            recordings: BTreeMap::new(),
            events: BTreeMap::new(),
        }
    }

    pub fn add_recording(&mut self, item: Recording) -> Result<(), ScreenRecordingError> {
        if item.name.trim().is_empty() {
            return Err(ScreenRecordingError::EmptyRecordingName);
        }
        let id = item.id.clone();
        if self.recordings.contains_key(&id) {
            return Err(ScreenRecordingError::DuplicateRecording(id.clone()));
        }
        self.recordings.insert(id, item);
        Ok(())
    }

    pub fn recording_count(&self) -> usize {
        self.recordings.len()
    }

    pub fn get_recording(&self, id: &str) -> Option<&Recording> {
        self.recordings.get(id)
    }

    pub fn add_event(&mut self, event: Event) -> Result<(), ScreenRecordingError> {
        if event.subject.trim().is_empty() {
            return Err(ScreenRecordingError::EmptyEventSubject);
        }
        self.events.insert(event.id.clone(), event);
        Ok(())
    }

    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    pub fn get_event(&self, id: &str) -> Option<&Event> {
        self.events.get(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_recording(id: &str, name: &str) -> Recording {
        Recording {
            id: id.into(),
            name: name.into(),
            kind: "default".into(),
            detail: String::new(),
        }
    }

    #[test]
    fn test_create() {
        let m = ScreenRecording::new("ScreenRecording");
        assert_eq!(m.name, "ScreenRecording");
        assert_eq!(m.recording_count(), 0);
        assert_eq!(m.event_count(), 0);
    }

    #[test]
    fn test_add_recording() {
        let mut m = ScreenRecording::new("ScreenRecording");
        m.add_recording(sample_recording("a1", "Alpha")).unwrap();
        assert_eq!(m.recording_count(), 1);
        assert!(m.get_recording("a1").is_some());
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = ScreenRecording::new("ScreenRecording");
        assert!(m.add_recording(sample_recording("x", "   ")).is_err());
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut m = ScreenRecording::new("ScreenRecording");
        m.add_recording(sample_recording("x", "One")).unwrap();
        assert!(m.add_recording(sample_recording("x", "Two")).is_err());
    }

    #[test]
    fn test_event_validation() {
        let mut m = ScreenRecording::new("ScreenRecording");
        let bad = Event { id: "e1".into(), subject: "".into(), detail: String::new(), timestamp: 0 };
        assert!(m.add_event(bad).is_err());
        let good = Event { id: "e1".into(), subject: "boot".into(), detail: String::new(), timestamp: 1 };
        m.add_event(good).unwrap();
        assert_eq!(m.event_count(), 1);
    }
}

/// Module extracted from the SigmaOS-system monolith.
pub mod sigmacapturemanager;
