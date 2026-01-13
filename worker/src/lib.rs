use base::Context;

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn hot_update(c: &mut dyn Context) {
    update(c);
}

pub fn update(c: &mut dyn Context) {
    c.draw_text(50., 50., "Hello world!");
}
