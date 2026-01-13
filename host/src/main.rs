use macroquad::prelude::*;

struct ContextImpl {}

impl base::Context for ContextImpl {
    fn draw_text(&mut self, x: f32, y: f32, text: &str) {
        let size = 30.0;
        let color = BLACK;
        draw_text(text, x, y, size, color);
    }
}

#[cfg(not(feature = "staticlink"))]
mod wrapper {
    pub unsafe extern "C" fn __cxa_thread_atexit_impl() {}

    #[allow(improper_ctypes_definitions)]
    type UpdateFuncT = extern "C" fn(&mut dyn base::Context) -> ();

    pub struct Worker {
        update_func: UpdateFuncT,
        lib: libloading::Library,
    }

    impl Worker {
        pub fn new() -> Self {
            let host_src = std::env::var("CARGO_MANIFEST_DIR").unwrap();
            let path = format!("{host_src}/../target/debug/libworker.so");
            unsafe {
                let lib = libloading::Library::new(path).unwrap();
                let symb: libloading::Symbol<UpdateFuncT> = lib.get(b"hot_update").unwrap();
                let update_func = *symb.into_raw();
                Self { lib, update_func }
            }
        }

        pub fn update(&mut self, context: &mut dyn base::Context) {
            (self.update_func)(context)
        }
    }
}

#[cfg(feature = "staticlink")]
mod wrapper {
    pub struct Worker {}

    impl Worker {
        pub fn new() -> Self {
            Self {}
        }

        pub fn update(&mut self, context: &mut dyn base::Context) {
            worker::update(context);
        }
    }
}

#[macroquad::main("MyGame")]
async fn main() {
    let context = &mut ContextImpl {};
    let mut worker = wrapper::Worker::new();
    loop {
        clear_background(WHITE);

        worker.update(context);

        next_frame().await
    }
}
