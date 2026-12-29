use framewell_core::render::effects::{Effect, Parameter};
use std::fmt::Write;

const PREAMBLE: &str = "package app.framewell.model

import app.framewell.R

internal data class EffectParameter(val labelRes: Int, val min: Float, val max: Float, val decimals: Int) {
    val range: ClosedFloatingPointRange<Float>
        get() = min..max
}

internal object EffectDeclarations {
";

pub fn generate(effects: &[Effect]) -> String {
    let mut text = PREAMBLE.to_owned();
    for effect in effects {
        write_effect(&mut text, effect);
    }
    text.push_str("}\n");
    text
}

fn write_effect(text: &mut String, effect: &Effect) {
    writeln!(text, "    internal object {} {{", pascal_case(effect.id)).unwrap();
    for parameter in &effect.parameters {
        write_parameter(text, parameter);
    }
    text.push_str("    }\n");
}

fn write_parameter(text: &mut String, parameter: &Parameter) {
    writeln!(
        text,
        "        val {} = EffectParameter(R.string.{}, {}f, {}f, {})",
        parameter.id, parameter.label_key, parameter.min, parameter.max, parameter.decimals
    )
    .unwrap();
}

fn pascal_case(id: &str) -> String {
    let mut chars = id.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
