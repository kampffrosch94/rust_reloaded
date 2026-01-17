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
    pub ptr: *mut u8,
    pub size: usize,
    pub align: usize,
}

impl PersistWrapper {
    pub fn new<T>(val: T) -> Self {
        let size = size_of::<T>();
        let align = align_of::<T>();
        let boxed = Box::new(val);
        let ptr = Box::into_raw(boxed) as *mut u8;
        PersistWrapper { ptr, size, align }
    }

    /// SAFETY: You may only get the type out you put in.
    pub unsafe fn ref_mut<T>(&mut self) -> &mut T {
        assert_eq!(align_of::<T>(), self.align);
        assert_eq!(size_of::<T>(), self.size);
        let ptr = self.ptr as *mut T;
        unsafe { &mut *ptr }
    }
}
