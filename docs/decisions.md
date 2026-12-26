# Decisions

Date: 2026-12-25

Scope: decisions taken by the agent from the Continuation PRD (Sections 4A.4, 8, 9 and 10), `docs/delivery.md`, `docs/rendering.md`, and read-only code checks. Every entry is a proposal. The owner may overrule any entry.

Item numbers in headings refer to the PRD's Section 10 list where one exists.

---

## ADR-001: Plug-and-play scope (PRD Section 10, item 8; Section 4A.4)

**Context.** Third-party effects need a route into the app. The PRD names three options. A: built-in modules compiled into the app. B: declarative packs, meaning a parameter schema and a GLSL fragment, validated on import. C: native or code plugins loaded at run time.

**Decision.** Option A for v1. Effects are built-in modules, registered through a registry (ARCH-2). Option B is a later P2 item, after the registry is stable. Option C is not in v1.

**Consequence.** Adding an effect means writing a module, adding one registration line and rebuilding the app. Third-party effects can be added without a rebuild only after B ships. Option C is avoided because a closed-source plugin would not be bound by AGPL-3.0 terms, and a plugin crash takes the app down. ARCH-14 stays open until the owner accepts this.

**Status:** proposed - taken by agent, owner may overrule

---

## ADR-002: FFmpeg (PRD Section 10, item 2)

**Context.** PR 1 has no format that Media3 cannot demux. Phases 0 to 3 need no FFmpeg. Gaps in import formats are tracked under GA-12.

**Decision.** Defer FFmpeg. If a format Media3 cannot demux is needed later, add a shared FFmpeg build that is LGPL-only, and build it only for that format.

**Consequence.** No build or licence change now. Any later FFmpeg build must stay LGPL-only and shared. Import-format gaps stay open until GA-12 is scoped.

**Status:** proposed - taken by agent, owner may overrule

---

## ADR-003: Frame interpolation (PRD Section 10, item 3; TL-8)

**Context.** TL-8 (Phase 8) needs frame interpolation for slow motion. The model is chosen after a benchmark. The two candidates are GPU optical-flow interpolation and an ML model.

**Decision.** Build GPU optical-flow interpolation first. Use an ML model only if the benchmark shows a clear gain.

**Consequence.** The interpolation decision in Gate 8 waits for benchmark data. The PRD does not define "clear gain". The owner should set that threshold before the benchmark runs, so the result can settle the choice.

**Status:** proposed - taken by agent, owner may overrule

---

## ADR-004: Audit ledger in the public repo (PRD Section 10, item 4; CT-0.2)

**Context.** `docs/audits/` holds the internal audit ledger, `framewell-modernization-ledger.md`. CT-0.2 asks whether it belongs in the public repo. The PRD recommends moving it out unless it helps contributors.

**Decision.** Recommend moving `docs/audits/` out of the public repo, unless the owner decides it helps contributors. This is a recommendation only. Nothing was moved or deleted.

**Consequence.** Moving or deleting the folder needs the owner's consent. Until then the ledger stays in the public repo. If the owner agrees, the move should be a separate change, reviewed on its own.

**Status:** proposed - taken by agent, owner may overrule. Not executed.

---

## ADR-005: Repository name (PRD Section 10, item 5)

**Context.** The PRD asks for the name to be confirmed before any repository is created. v0.1 Section 12, open question 1, says the same. The local folder is already named `framewell`.

**Decision.** Confirm `framewell` before any repository is created. This document creates no repository.

**Consequence.** Repository creation waits for the owner. A new repository is visible outside the machine, so it stays on the owner's list.

**Status:** proposed - taken by agent, owner may overrule

---

## ADR-006: Ducking curve (AU-5, Phase 3)

**Context.** `core/src/audio/analysis/ducking.rs` smooths attack and release with a one-pole filter. Each sample moves the gain toward its target by a factor of exp(-window_ms / time_ms). So `attack_ms` and `release_ms` are time constants. The AU-5 acceptance text says the music "drops by the set amount within the attack time". A one-pole curve approaches its target and never reaches it in finite time.

**Decision.** Keep the curve as it is. The full drop is reached after about 5 times `attack_ms`. At that point about 0.7 percent of the drop remains (e^-5). Release works the same way.

**Consequence.** The AU-5 golden test should measure the drop at about 5 times `attack_ms`. The AU-5 wording in the PRD should change to match. That wording change needs owner approval.

**Status:** proposed - taken by agent, owner may overrule

---

## ADR-007: Fade-out in the transition model (ARCH-6, Section 4A.2)

**Context.** `app/src/main/java/app/framewell/model/Project.kt` stores `fadeInUs`, `fadeOutUs` and `transitionIn`. `app/src/main/java/app/framewell/model/UnifiedTransitions.kt` already derives a unified list from them. A non-zero `fadeOutUs` becomes an outgoing `fadeFromBlack` transition. ARCH-6 asks for one transition model, with the old fields migrating under GA-3.

**Decision.** A fade-out is represented as an outgoing FadeFromBlack in the unified model. The old fields stay the stored truth. The unified list is derived from them until GA-3.

**Consequence.** Saved projects keep their current format and need no migration now. Writing new transition data straight into the unified model would make it the stored truth, so that waits for GA-3. Old projects must still render the same output, which the ARCH-6 golden test checks.

**Status:** proposed - taken by agent, owner may overrule

---

## ADR-008: Clip warning threshold (AU-16, Phase 3)

**Context.** The live recording meter, `app/src/main/java/app/framewell/device/recording/LevelMeter.kt`, sets `CLIP_THRESHOLD` to 32000 against a full scale of 32768. That is about -0.2 dBFS. The Rust analysis in `core/src/audio/analysis/level.rs` flags clipping only above 0 dBFS. AU-16 says the clip warning "fires above 0 dBFS". 16-bit PCM cannot exceed 0 dBFS.

**Decision.** Keep the -0.2 dBFS threshold on the live meter.

**Consequence.** The AU-16 wording needs to change to -0.2 dBFS, with owner approval. As written, a raw 16-bit source can never trigger the warning. The Rust clip flag and the meter now use different thresholds. The owner decides whether to align them.

**Status:** proposed - taken by agent, owner may overrule

---

## ADR-009: Owner of gain, pan and fades (Phase 3)

**Context.** Clip gain, pan and fades are applied in Kotlin, in `app/src/main/java/app/framewell/render/audio/AudioShaping.kt`. A read-only search found no pan or fade code under `core/src/audio`. Rust still handles analysis and other DSP, such as ducking.

**Decision.** Kotlin owns gain, pan and fades. The Rust copy of this shaping is not in the tree.

**Consequence.** There is one implementation for clip gain, pan and fades. Changes to these controls belong in `AudioShaping.kt`.

**Status:** proposed - taken by agent, owner may overrule

---

## ADR-010: Renderer migration and Gate 1A (ARCH-4, ARCH-5; Section 4A.3)

**Context.** Gate 1A requires every current effect to render the same as PR 1 on GLES, checked with golden tests. Effect descriptions live in `app/src/main/java/app/framewell/render/effects/`. `render/visual` imports them in `Motion.kt` and `KeyframeSampler.kt`, for parameter and built-in metadata. The shader and draw path, `ClipShaderSource.kt` and `ClipVisualShaderProgram.kt`, does not read the descriptions.

**Decision.** Do not switch the shader path to the descriptions yet. Parity needs GLES golden frames captured on a device. Until those exist, the descriptions are not the source for render stages.

**Consequence.** ARCH-4 (GLES side) and ARCH-5 (fusion) cannot close on desk checks. The golden frames need a device run. The PRD risk table notes there is only one test device (Section 8), so the frames come from one chip until a second device exists.

**Status:** proposed - taken by agent, owner may overrule

---

## Open items needing the owner

1. **Second test device (RC-3).** Name a device from a different chip vendor (PRD Section 10, item 6). RC-3 needs it before release, and Gate 1 to 9 results are recorded on it.
2. **Google developer verification.** Decide whether to register before public release (PRD Section 10, item 7; v0.1 open question 3).
3. **Release signing.** The PRD records no decision. The owner decides the signing approach before the release candidate (Phase 10).
4. **Huawei licence review (CT-7.2).** A written review of the Huawei developer agreement and redistribution terms is required before any Huawei library ships in the APK. The PRD notes the agreement page was not read in full (Section 9).
