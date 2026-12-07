#![forbid(unsafe_code)]
//! Craft non-linear video timeline and clip-cut engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FilmError {
    #[error("invalid clip range: in_ms={in_ms} >= out_ms={out_ms}")]
    InvalidTrim { in_ms: u64, out_ms: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoClip {
    pub id: String,
    pub start_ms: u64,
    pub in_ms: u64,
    pub out_ms: u64,
}

impl VideoClip {
    pub fn new(
        id: impl Into<String>,
        start_ms: u64,
        in_ms: u64,
        out_ms: u64,
    ) -> Result<Self, FilmError> {
        if in_ms >= out_ms {
            return Err(FilmError::InvalidTrim { in_ms, out_ms });
        }
        Ok(Self {
            id: id.into(),
            start_ms,
            in_ms,
            out_ms,
        })
    }

    pub fn duration_ms(&self) -> u64 {
        self.out_ms - self.in_ms
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Timeline {
    pub fps: u32,
    pub clips: Vec<VideoClip>,
}

impl Timeline {
    pub fn total_duration_ms(&self) -> u64 {
        self.clips
            .iter()
            .map(|c| c.start_ms + c.duration_ms())
            .max()
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timeline_duration_calculation_aaa() {
        // Arrange
        let mut tl = Timeline {
            fps: 60,
            clips: Vec::new(),
        };
        tl.clips.push(VideoClip::new("intro", 0, 0, 3000).unwrap());
        tl.clips
            .push(VideoClip::new("main", 3000, 500, 5500).unwrap());

        // Act
        let total = tl.total_duration_ms();

        // Assert
        assert_eq!(total, 8000);
    }

    #[test]
    fn test_invalid_clip_trim_fails_fast_aaa() {
        // Arrange & Act
        let res = VideoClip::new("bad", 0, 2000, 1000);

        // Assert
        assert!(matches!(res, Err(FilmError::InvalidTrim { .. })));
    }
}
