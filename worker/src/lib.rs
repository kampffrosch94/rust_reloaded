use base::{Context, Input, PersistWrapper};
use nanoserde::{DeJson, SerJson};

pub struct PersistentState {
    hot_save: Option<String>,
    game_state: Option<GameState>,
}

impl PersistentState {
    pub fn new() -> Self {
        Self {
            hot_save: None,
            game_state: Some(GameState { x: 50., y: 50. }),
        }
    }
}

#[derive(DeJson, SerJson)]
pub struct GameState {
    x: f32,
    y: f32,
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn hot_create() -> PersistWrapper {
    let state = PersistentState::new();
    PersistWrapper::new(state)
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn before_reload(state: &mut PersistWrapper) {
    println!("Hot-saving state");
    let state: &mut PersistentState = unsafe { state.ref_mut() };
    let s = SerJson::serialize_json(state.game_state.as_ref().unwrap());
    state.hot_save = Some(s);
    state.game_state = None;
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn after_reload(state: &mut PersistWrapper) {
    println!("Hot-loading state");
    let state: &mut PersistentState = unsafe { state.ref_mut() };
    let s = state.hot_save.as_ref().unwrap();
    let game_state = DeJson::deserialize_json(s).unwrap();
    state.game_state = Some(game_state);
    state.hot_save = None;
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn hot_update(c: &mut dyn Context, state: &mut PersistWrapper) {
    let state: &mut PersistentState = unsafe { state.ref_mut() };
    update(c, state);
}

pub fn update(c: &mut dyn Context, state: &mut PersistentState) {
    let state = state.game_state.as_mut().unwrap();

    let (mut dx, mut dy) = (0, 0);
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
