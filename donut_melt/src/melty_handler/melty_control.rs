#[derive(Debug)]
pub enum Mode {
    MELTY,
    TANK,
    FAST_TANK,
}

#[derive(Debug)]
pub enum Direction {
    NORMAL,
    REVERSE,
}

#[derive(Debug, Clone)]
pub struct Controller {
    pub mode: Mode,
    pub direction: Direction,
    pub left_x: f32,
    pub left_y: f32,
    pub right_x: f32,
    pub right_y: f32,
}

impl Controller {
    pub fn new(mode: Mode, direction: Direction, left_x: f32, left_y: f32, right_x: f32, right_y: f32) -> Self {
        assert!(left_x >= -1.0 && left_x <= 1.0, "all Controllers must have -1 <= left_x <= 1");
        assert!(left_y >= -1.0 && left_y <= 1.0, "all Controllers must have -1 <= left_y <= 1");
        assert!(right_x >= -1.0 && right_x <= 1.0, "all Controllers must have -1 <= right_x <= 1");
        assert!(right_y >= -1.0 && right_y <= 1.0, "all Controllers must have -1 <= right_y <= 1");

        Controller { mode, direction, left_x, left_y, right_x, right_y }
    }
}