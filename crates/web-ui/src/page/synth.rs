use std::rc::Rc;

use tl_audio::{AdsrParams, EnvelopeParams, Partial};
use tl_wgpu::WgpuDevice;
use wasm_bindgen::JsValue;

use crate::{PartialWidget, Page, add_div};

pub struct Synth;


impl Synth {
    pub fn mount(page: &Page, gpu: &Rc<WgpuDevice>) -> Result<(), JsValue> {
        let doc = &page.document;
        let root = add_div(doc, &page.content, "synth-panel")?;

        let initial_partial = Partial::Harmonic {
            ratio: 1.0,
            gain: 0.8,
            env: EnvelopeParams::Adsr(AdsrParams {
                attack_sec: 0.05,
                decay_sec: 0.40,
                sustain_level: 0.80,
                release_sec: 0.30,
            }),
        };

        PartialWidget::mount(
            doc,
            &root,
            gpu,
            "Partial 1",
            initial_partial,
            1.0,

            |_updated_partial| {},
        )?;

        Ok(())
    }
}
