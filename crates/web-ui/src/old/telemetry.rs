// use tl_rtos::WorkerTelemetry; 
// use wasm_bindgen::prelude::*;
// use web_sys::{Document, Element};


 
// pub struct TelemetryHud {
//     el: Element,
// }

// impl TelemetryHud {
//     pub fn add(doc: &Document, parent: &Element) -> Result<Self, JsValue> {
//         let el = doc.create_element("div")?;
//         el.set_class_name("telemetry-hud");
//         el.set_text_content(Some("CPU: --% | Rate: -- Hz | Skips: 0"));
//         parent.append_child(&el)?;
//         Ok(Self { el })
//     }

//     pub fn update(&self, telem: &WorkerTelemetry) {
//         self.el.set_text_content(Some(&format!(
//             "CPU: {:.2}% | Rate: {:.0} Hz | Skips: {}",
//             telem.utilization, telem.hz, telem.skip_count
//         )));
//     }
// }