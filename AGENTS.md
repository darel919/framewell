# Framewell agent instructions

## Language boundary

- Kotlin is strictly for UI and UX.
- All functionality belongs in the Rust engine (`core/`). This covers editing rules, the project model and file formats, transitions and effects, audio processing, import, export and archive logic, device policy, and every other decision that is not presentation.
- Some Android APIs can only be called from Kotlin (Media3, MediaCodec, Storage Access Framework, services, LiteRT). Keep those calls in thin adapters that make no decisions: Rust decides, Kotlin performs the call and reports the result.
- Existing Kotlin that holds functionality predates this rule. Do not extend it. When a change touches it, move that logic to Rust first.
- Do not duplicate a Rust type or rule in Kotlin beyond what the UI needs to display it.
