//! A generation counter on an element, for telling whether an asynchronous
//! step — an animation that has just ended — still belongs to the latest
//! request made of the element, or a newer one has taken it over meanwhile.

use js_sys::Reflect;
use wasm_bindgen::JsValue;
use web_sys::Element;

/// The counter is a property on the element object rather than an attribute,
/// so htmx doesn't snapshot it into the history cache.
const GENERATION: &str = "wgGeneration";

pub fn generation(owner: &Element) -> u32 {
    Reflect::get(owner, &JsValue::from_str(GENERATION))
        .ok()
        .and_then(|value| value.as_f64())
        .map(|value| value as u32)
        .unwrap_or(0)
}

/// Starts a new request of the owner, outdating any running one.
pub fn bump_generation(owner: &Element) -> u32 {
    let generation = generation(owner) + 1;
    Reflect::set(owner, &JsValue::from_str(GENERATION), &JsValue::from(generation)).ok();
    generation
}
