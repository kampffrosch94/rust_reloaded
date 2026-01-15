pub trait Context {
    fn draw_text(&mut self, x: f32, y: f32, text: &str);
    fn is_pressed(&self, input: Input) -> bool;
}

pub enum Input {
    Left,
    Right,
    Up,
    Down,
}

/// Wrapper for state that is persisted between reloads
#[repr(C)]
pub struct PersistWrapper {
    pub ptr: *mut std::ffi::c_void,
    pub size: usize,
    pub align: usize,
}
