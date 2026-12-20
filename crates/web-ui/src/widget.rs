 
use web_sys::{Element};


/// Base contract for all stateful HTML components.
pub trait Widget {
    fn root(&self) -> &Element;

    fn set_visible(&self, visible: bool) {
        let style = if visible { "" } else { "display: none;" };
        let _ = self.root().set_attribute("style", style);
    }
}

/// Extension for widgets bound to a typed value `T`.
pub trait ValueWidget<T>: Widget {
    fn set_value(&self, value: T);
}

impl<W: Widget> Widget for std::rc::Rc<W> {
    fn root(&self) -> &Element {
        (**self).root()
    }
}

fn format_max_sec(v: f32) -> String {
    if (v.fract()).abs() < 0.005 {
        format!("{v:.0}")
    } else {
        format!("{v:.2}")
    }
}