# Framewell agent instructions

## Language boundary

- Kotlin is strictly for UI and UX.
- All functionality belongs in the Rust engine (`core/`). This covers editing rules, the project model and file formats, transitions and effects, audio processing, import, export and archive logic, device policy, and every other decision that is not presentation.
- Some Android APIs can only be called from Kotlin (Media3, MediaCodec, Storage Access Framework, services, LiteRT). Keep those calls in thin adapters that make no decisions: Rust decides, Kotlin performs the call and reports the result.
- Existing Kotlin that holds functionality predates this rule. Do not extend it. When a change touches it, move that logic to Rust first.
- Do not duplicate a Rust type or rule in Kotlin beyond what the UI needs to display it.

## No legacy

- The newest version is the only version. Support nothing older: no legacy modes, no migrations, no upgrade previews, no compatibility shims or fallbacks for old project files, formats, caches, proxies or colour behaviour.
- When a format or rule changes, replace it and delete the old code and its tests.
- Data in an older shape is refused with a clear error. Never convert it, and never overwrite or delete the file.

## Product bar

Framewell must do accurate colour correction, never crash, use the hardware as fully as it can, and be trustworthy. Treat these as acceptance criteria for every change.

### Colour accuracy

- What the editor sees must match what it exports. Preview, scopes and export share one Rust definition of each transform.
- State the colour space, transfer function and bit depth of every buffer a change reads or writes. Never grade, blend or scope HDR values as SDR.
- An untouched clip passes through unchanged. Do not reduce precision below the source's.
- Back colour maths with tests against reference values.

### Stability

- A crash is a release blocker. No input, device, driver or missing codec may bring the app down.
- Rust reachable from the app returns errors. No panics, unchecked indexing or `unwrap` on outside data, and nothing unwinds across JNI.
- A failing effect, renderer or decoder is contained, reported to the user and replaced by a working fallback.
- Never lose or corrupt the user's project. Save atomically and keep recovery working.

### Performance

- Push the hardware: decode, process and encode on the GPU and hardware codecs, with zero-copy paths where the device allows.
- Never stall the UI or playback thread. Measure before and after a performance claim.
- Speed never buys lower accuracy or stability without telling the user.

### Trust

- Never show a value, label, scope or test result that was not really measured. Show "unavailable" instead.
- Say when the picture is an approximation: proxy, tone-mapped, reduced resolution or a fallback renderer.
- Record what is unverified or unsupported in `docs/known-limits.md`.

## Dependencies

- The user gives standing consent to add project dependencies, SDKs and models that the work needs. Add them without asking.
- First check whether the same result can be built natively without an external dependency. If it can, build it natively.
- If it cannot, add the dependency. Record its source, version and licence in `docs/`, pin it, and verify downloads by checksum.
- This covers dependencies of this project only. System packages and toolchains on the development machine still follow the global rules.
