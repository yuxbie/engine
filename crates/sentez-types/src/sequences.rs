use crate::Color3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NumberRange {
    pub min: f32,
    pub max: f32,
}

impl NumberRange {
    pub const fn new(min: f32, max: f32) -> Self {
        Self { min, max }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NumberSequenceKeypoint {
    pub time: f32,
    pub value: f32,
    pub envelope: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NumberSequence {
    pub keypoints: Vec<NumberSequenceKeypoint>,
}

impl Default for NumberSequence {
    fn default() -> Self {
        Self::constant(0.0)
    }
}

impl NumberSequence {
    pub fn constant(value: f32) -> Self {
        let point = NumberSequenceKeypoint {
            time: 0.0,
            value,
            envelope: 0.0,
        };
        Self {
            keypoints: vec![point, NumberSequenceKeypoint { time: 1.0, ..point }],
        }
    }

    pub fn normalized(mut self) -> Self {
        for point in &mut self.keypoints {
            point.time = point.time.clamp(0.0, 1.0);
            point.envelope = point.envelope.max(0.0);
        }
        self.keypoints.sort_by(|a, b| a.time.total_cmp(&b.time));
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ColorSequenceKeypoint {
    pub time: f32,
    pub color: Color3,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColorSequence {
    pub keypoints: Vec<ColorSequenceKeypoint>,
}

impl Default for ColorSequence {
    fn default() -> Self {
        Self::constant(Color3::default())
    }
}

impl ColorSequence {
    pub fn constant(color: Color3) -> Self {
        Self {
            keypoints: vec![
                ColorSequenceKeypoint { time: 0.0, color },
                ColorSequenceKeypoint { time: 1.0, color },
            ],
        }
    }

    pub fn normalized(mut self) -> Self {
        for point in &mut self.keypoints {
            point.time = point.time.clamp(0.0, 1.0);
        }
        self.keypoints.sort_by(|a, b| a.time.total_cmp(&b.time));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequences_normalize_time_order_and_envelope() {
        let sequence = NumberSequence {
            keypoints: vec![
                NumberSequenceKeypoint {
                    time: 2.0,
                    value: 1.0,
                    envelope: -1.0,
                },
                NumberSequenceKeypoint {
                    time: -1.0,
                    value: 0.0,
                    envelope: 0.0,
                },
            ],
        }
        .normalized();
        assert_eq!(sequence.keypoints[0].time, 0.0);
        assert_eq!(sequence.keypoints[1].time, 1.0);
        assert_eq!(sequence.keypoints[1].envelope, 0.0);
    }
}
