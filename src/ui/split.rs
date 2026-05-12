#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDirection {
    None,
    Horizontal,
    Vertical,
}

impl Default for SplitDirection {
    fn default() -> Self {
        Self::None
    }
}

/// Split screen state
#[derive(Default)]
pub struct SplitState {
    pub direction: SplitDirection,
    pub split_ratio: f32,
}

impl SplitState {
    pub fn new() -> Self {
        Self {
            direction: SplitDirection::None,
            split_ratio: 0.5,
        }
    }

    pub fn toggle_horizontal(&mut self) {
        self.direction = if self.direction == SplitDirection::Horizontal {
            SplitDirection::None
        } else {
            SplitDirection::Horizontal
        };
    }

    pub fn toggle_vertical(&mut self) {
        self.direction = if self.direction == SplitDirection::Vertical {
            SplitDirection::None
        } else {
            SplitDirection::Vertical
        };
    }
}
