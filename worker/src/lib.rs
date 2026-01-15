use base::{Context, Input, PersistWrapper};

pub struct PersistentState {
    x: f32,
    y: f32,
}

impl PersistentState {
    pub fn new() -> Self {
        Self { x: 50., y: 50. }
    }
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn hot_create() -> PersistWrapper {
    let state = PersistentState::new();
    PersistWrapper::new(state)
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn hot_update(c: &mut dyn Context, state: &mut PersistWrapper) {
    let state: &mut PersistentState = unsafe { state.ref_mut() };
    update(c, state);
}

pub fn update(c: &mut dyn Context, state: &mut PersistentState) {
    let (mut dx, mut dy) = (0,0);
    if c.is_pressed(Input::Left) {
        dx -= 1;
    }
    if c.is_pressed(Input::Right) {
        dx += 1;
    }
    if c.is_pressed(Input::Up) {
        dy -= 1;
    }
    if c.is_pressed(Input::Down) {
        dy += 1;
    }

    let distance = 30.;
    state.x += dx as f32 * distance;
    state.y += dy as f32 * distance;

    c.draw_text(state.x, state.y, "Hello world!");
}
