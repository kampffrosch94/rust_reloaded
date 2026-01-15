use base::Input;
use macroquad::prelude::*;

struct ContextImpl {}

impl base::Context for ContextImpl {
    fn draw_text(&mut self, x: f32, y: f32, text: &str) {
        let size = 30.0;
        let color = BLACK;
        draw_text(text, x, y, size, color);
    }

    fn is_pressed(&self, input: Input) -> bool {
        match input {
            Input::Left => is_key_pressed(KeyCode::A),
            Input::Right => is_key_pressed(KeyCode::D),
            Input::Up => is_key_pressed(KeyCode::W),
            Input::Down => is_key_pressed(KeyCode::S),
        }
    }
}

#[cfg(not(feature = "staticlink"))]
mod wrapper {
    use std::time::SystemTime;

    use base::PersistWrapper;

    pub unsafe extern "C" fn __cxa_thread_atexit_impl() {}

    #[allow(improper_ctypes_definitions)]
    type UpdateFuncT = extern "C" fn(c: &mut dyn base::Context, state: &mut PersistWrapper) -> ();

    #[allow(improper_ctypes_definitions)]
    type CreateFuncT = extern "C" fn() -> PersistWrapper;

    #[allow(improper_ctypes_definitions)]
    type AfterReloadFuncT = extern "C" fn(state: &mut PersistWrapper);

    #[allow(improper_ctypes_definitions)]
    type BeforeReloadFuncT = extern "C" fn(state: &mut PersistWrapper);

    pub struct Worker {
        update_func: UpdateFuncT,
        create_func: CreateFuncT,
        before_reload_func: BeforeReloadFuncT,
        after_reload_func: AfterReloadFuncT,
        #[expect(unused)]
        lib: libloading::Library,
        creation_time: SystemTime,
    }

    impl Worker {
        fn path() -> String {
            let host_src = std::env::var("CARGO_MANIFEST_DIR").unwrap();
            format!("{host_src}/../target/debug/libworker.so")
        }

        fn creation_time() -> SystemTime {
            std::fs::metadata(Self::path()).unwrap().created().unwrap()
        }

        pub fn new() -> Self {
            unsafe {
                let lib = libloading::Library::new(Self::path()).unwrap();
                let symb: libloading::Symbol<UpdateFuncT> = lib.get(b"hot_update").unwrap();
                let update_func = *symb.into_raw();
                let symb: libloading::Symbol<CreateFuncT> = lib.get(b"hot_create").unwrap();
                let create_func = *symb.into_raw();
                let symb: libloading::Symbol<AfterReloadFuncT> = lib.get(b"after_reload").unwrap();
                let after_reload_func = *symb.into_raw();
                let symb: libloading::Symbol<BeforeReloadFuncT> =
                    lib.get(b"before_reload").unwrap();
                let before_reload_func = *symb.into_raw();
                Self {
                    lib,
                    update_func,
                    create_func,
                    after_reload_func,
                    before_reload_func,
                    creation_time: Self::creation_time(),
                }
            }
        }

        pub fn update(&mut self, context: &mut dyn base::Context, state: &mut PersistWrapper) {
            (self.update_func)(context, state)
        }
    }

    pub struct WorkerWrapper {
        inner: Option<Worker>,
        state: PersistWrapper,
    }

    impl WorkerWrapper {
        pub fn new() -> Self {
            let inner = Worker::new();
            let state = (inner.create_func)();
            Self {
                inner: Some(Worker::new()),
                state,
            }
        }

        pub fn refresh(&mut self) {
            let old = self.inner.as_ref().unwrap().creation_time;
            let new = Worker::creation_time();
            if new > old {
                (self.inner.as_ref().unwrap().before_reload_func)(&mut self.state);
                // first drop (and thereby unload) the old library
                self.inner = None;
                // then we can load a fresh one
                let worker = Worker::new();
                (worker.after_reload_func)(&mut self.state);
                self.inner = Some(worker);
            }
        }

        pub fn update(&mut self, context: &mut dyn base::Context) {
            self.refresh();
            let worker = self.inner.as_mut().unwrap();
            let state = &mut self.state;
            worker.update(context, state);
        }
    }
}

#[cfg(feature = "staticlink")]
mod wrapper {
    pub struct WorkerWrapper {
        state: worker::PersistentState,
    }

    impl WorkerWrapper {
        pub fn new() -> Self {
            Self {
                state: worker::PersistentState::new(),
            }
        }

        pub fn update(&mut self, context: &mut dyn base::Context) {
            worker::update(context, &mut self.state);
        }
    }
}

#[macroquad::main("MyGame")]
async fn main() {
    let context = &mut ContextImpl {};
    let mut worker = wrapper::WorkerWrapper::new();
    loop {
        clear_background(WHITE);

        worker.update(context);

        next_frame().await
    }
}
