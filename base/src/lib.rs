pub trait Context {
    fn draw_text(&mut self, x: f32, y: f32, text: &str);
}
