mod field_group; 
mod gpu_canvas;
mod slider;
mod select;
mod envelope; 
mod partial; 

pub use field_group::*; 
pub use gpu_canvas::*;
pub use slider::*;
pub use select::*;
pub use envelope::*; 
pub use partial::*; 

pub enum ControlKind<T> {
    Slider {
        min: f32,
        max: f32,
        step: f32,
        unit: &'static str,
        get: fn(&T) -> f32,
        set: fn(&mut T, f32),
    },
    Toggle {
        get: fn(&T) -> bool,
        set: fn(&mut T, bool),
    },
    EnumSelect {
        options: &'static [&'static str],
        get: fn(&T) -> usize,
        set: fn(&mut T, usize),
    },
}

pub struct ControlDef<T> {
    pub label: &'static str,
    pub kind: ControlKind<T>,
}