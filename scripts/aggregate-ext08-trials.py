#!/usr/bin/env python3
import argparse
import hashlib
import json
import math
import os
import re
import sys
import tempfile
from pathlib import Path


class InputError(Exception):
    pass


def require(condition, message):
    if not condition:
        raise InputError(message)


def object_value(value, label):
    require(isinstance(value, dict), f"{label} must be an object")
    return value


def array_value(value, label):
    require(isinstance(value, list), f"{label} must be an array")
    return value


def string_value(value, label):
    require(isinstance(value, str) and value.strip(), f"{label} must be a non-empty string")
    return value.strip()


def number_value(value, label, minimum=0):
    require(isinstance(value, (int, float)) and not isinstance(value, bool), f"{label} must be a number")
    number = float(value)
    require(math.isfinite(number), f"{label} must be finite")
    if minimum is not None:
        require(number >= minimum, f"{label} must be at least {minimum}")
    return number


def boolean_value(value, label):
    require(isinstance(value, bool), f"{label} must be a boolean")
    return value


def sha256_file(path):
    digest = hashlib.sha256()
    with path.open("rb") as evidence_file:
        for chunk in iter(lambda: evidence_file.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def validate_evidence(entries, base, label):
    entries = array_value(entries, label)
    require(entries, f"{label} must reference at least one captured evidence file")
    checked = []
    for index, raw_entry in enumerate(entries):
        entry = object_value(raw_entry, f"{label}[{index}]")
        relative = string_value(entry.get("path"), f"{label}[{index}].path")
        expected = string_value(entry.get("sha256"), f"{label}[{index}].sha256").lower()
        require(re.fullmatch(r"[0-9a-f]{64}", expected) is not None, f"{label}[{index}].sha256 must be a SHA-256 digest")
        relative_path = Path(relative)
        require(not relative_path.is_absolute() and ".." not in relative_path.parts, f"{label}[{index}].path must stay inside the evidence directory")
        try:
            evidence_path = (base / relative_path).resolve(strict=True)
        except OSError as error:
            raise InputError(f"{label}[{index}].path cannot be read: {relative}") from error
        require(base.resolve() in evidence_path.parents, f"{label}[{index}].path resolves outside the evidence directory")
        require(evidence_path.is_file(), f"{label}[{index}].path is not a file: {relative}")
        observed = sha256_file(evidence_path)
        require(observed == expected, f"{label}[{index}].sha256 does not match {relative}")
        checked.append({"path": relative, "sha256": observed})
    return checked


def summarize(values):
    ordered = sorted(values)
    rank = max(1, math.ceil(0.95 * len(ordered)))
    return {
        "count": len(ordered),
        "median": statistics_median(ordered),
        "p95": ordered[rank - 1],
        "worst": ordered[-1],
    }


def statistics_median(ordered):
    middle = len(ordered) // 2
    if len(ordered) % 2:
        return ordered[middle]
    return (ordered[middle - 1] + ordered[middle]) / 2


def validate_run(run, base):
    run = object_value(run, "run")
    for field in (
        "runId",
        "deviceModel",
        "androidBuild",
        "appBuild",
        "appRevision",
        "policyRevision",
        "route",
        "backend",
        "surfaceFormat",
        "connectionMode",
        "adapterOrDock",
        "sinkModel",
        "displayMode",
        "decoder",
        "measurementMethod",
    ):
        string_value(run.get(field), f"run.{field}")
    require(run["connectionMode"] in ("physical", "simulated"), "run.connectionMode must be physical or simulated")
    fixture = object_value(run.get("fixture"), "run.fixture")
    string_value(fixture.get("id"), "run.fixture.id")
    fixture_digest = string_value(fixture.get("sha256"), "run.fixture.sha256").lower()
    require(re.fullmatch(r"[0-9a-f]{64}", fixture_digest) is not None, "run.fixture.sha256 must be a SHA-256 digest")
    fixture_path = string_value(fixture.get("path"), "run.fixture.path")
    validate_evidence([{"path": fixture_path, "sha256": fixture_digest}], base, "run.fixture")
    resolution = object_value(run.get("resolution"), "run.resolution")
    require(resolution.get("width") == 1920 and resolution.get("height") == 1080, "run.resolution must be 1920x1080")
    number_value(run.get("sequenceFrameRate"), "run.sequenceFrameRate", 0.001)
    require(object_value(run.get("target"), "run.target"), "run.target must not be empty")
    require(object_value(run.get("sourceFacts"), "run.sourceFacts"), "run.sourceFacts must not be empty")
    transform_order = array_value(run.get("transformOrder"), "run.transformOrder")
    require(transform_order, "run.transformOrder must name the measured transform order")
    for index, item in enumerate(transform_order):
        string_value(item, f"run.transformOrder[{index}]")
    number_value(run.get("sustainedLoadSeconds"), "run.sustainedLoadSeconds")
    errors = array_value(run.get("errors"), "run.errors")
    for index, error in enumerate(errors):
        string_value(error, f"run.errors[{index}]")
    return run


def validate_trial(trial, index, run, base):
    label = f"trials[{index}]"
    trial = object_value(trial, label)
    string_value(trial.get("id"), f"{label}.id")
    require(boolean_value(trial.get("presentationSurfaceReady"), f"{label}.presentationSurfaceReady"), f"{label} has no valid presentation surface")
    require(boolean_value(trial.get("timelineFrameReady"), f"{label}.timelineFrameReady"), f"{label} has no ready timeline frame")
    number_value(trial.get("loadWindowSeconds"), f"{label}.loadWindowSeconds", 0.001)
    number_value(trial.get("firstSubmittedFrameMs"), f"{label}.firstSubmittedFrameMs")
    number_value(trial.get("steadyMaxSubmissionSkewUs"), f"{label}.steadyMaxSubmissionSkewUs")
    number_value(trial.get("pausedLocalPtsUs"), f"{label}.pausedLocalPtsUs", None)
    number_value(trial.get("pausedExternalPtsUs"), f"{label}.pausedExternalPtsUs", None)
    if run["connectionMode"] == "physical":
        number_value(trial.get("cableToPictureMs"), f"{label}.cableToPictureMs")
        number_value(trial.get("physicalTvLatencyMs"), f"{label}.physicalTvLatencyMs")
        require(
            trial.get("physicalLatencyMethod") == "frame-counter-and-synchronized-capture",
            f"{label}.physicalLatencyMethod must be frame-counter-and-synchronized-capture",
        )
    else:
        require(trial.get("cableToPictureMs") is None, f"{label}.cableToPictureMs must be null for a simulated route")
        require(trial.get("physicalTvLatencyMs") is None, f"{label}.physicalTvLatencyMs must be null for a simulated route")
        require(trial.get("physicalLatencyMethod") is None, f"{label}.physicalLatencyMethod must be null for a simulated route")
    paired = {}
    for mode in ("singleDisplay", "externalDisplay"):
        metrics = object_value(trial.get(mode), f"{label}.{mode}")
        names = ["localDroppedFrames", "renderTimeP95Ms", "gpuMemoryPeakMiB", "audioDriftAbsMs", "thermalDeltaC"]
        if mode == "externalDisplay":
            names.append("externalDroppedFrames")
        paired[mode] = {
            name: number_value(metrics.get(name), f"{label}.{mode}.{name}", None if name == "thermalDeltaC" else 0)
            for name in names
        }
    evidence = validate_evidence(trial.get("evidence"), base, f"{label}.evidence")
    return {
        "id": trial["id"],
        "loadWindowSeconds": float(trial["loadWindowSeconds"]),
        "firstSubmittedFrameMs": float(trial["firstSubmittedFrameMs"]),
        "cableToPictureMs": None if run["connectionMode"] == "simulated" else float(trial["cableToPictureMs"]),
        "physicalTvLatencyMs": None if run["connectionMode"] == "simulated" else float(trial["physicalTvLatencyMs"]),
        "pausedPtsSkewUs": abs(float(trial["pausedLocalPtsUs"]) - float(trial["pausedExternalPtsUs"])),
        "steadySubmissionSkewFrames": float(trial["steadyMaxSubmissionSkewUs"]) * float(run["sequenceFrameRate"]) / 1_000_000,
        "singleDisplay": paired["singleDisplay"],
        "externalDisplay": paired["externalDisplay"],
        "evidence": evidence,
    }


def validate_recovery(recovery, base):
    recovery = object_value(recovery, "recoveryAfter30Minutes")
    observed = boolean_value(recovery.get("observed"), "recoveryAfter30Minutes.observed")
    recovery_ms = recovery.get("timeMs")
    if observed:
        recovery_ms = number_value(recovery_ms, "recoveryAfter30Minutes.timeMs")
    else:
        require(recovery_ms is None, "recoveryAfter30Minutes.timeMs must be null when recovery was not observed")
    evidence = validate_evidence(recovery.get("evidence"), base, "recoveryAfter30Minutes.evidence")
    return {"observed": observed, "timeMs": recovery_ms, "evidence": evidence}


def summarize_metrics(trials):
    fields = {
        "firstSubmittedFrameMs": [trial["firstSubmittedFrameMs"] for trial in trials],
        "pausedPtsSkewUs": [trial["pausedPtsSkewUs"] for trial in trials],
        "steadySubmissionSkewFrames": [trial["steadySubmissionSkewFrames"] for trial in trials],
    }
    if trials and trials[0]["cableToPictureMs"] is not None:
        fields["cableToPictureMs"] = [trial["cableToPictureMs"] for trial in trials]
        fields["physicalTvLatencyMs"] = [trial["physicalTvLatencyMs"] for trial in trials]
    summaries = {name: summarize(values) for name, values in fields.items()}
    for mode in ("singleDisplay", "externalDisplay"):
        summaries[mode] = {
            name: summarize([trial[mode][name] for trial in trials])
            for name in sorted(trials[0][mode])
        }
    delta_names = ("localDroppedFrames", "renderTimeP95Ms", "gpuMemoryPeakMiB", "audioDriftAbsMs", "thermalDeltaC")
    summaries["externalMinusSingleDisplay"] = {
        name: summarize([trial["externalDisplay"][name] - trial["singleDisplay"][name] for trial in trials])
        for name in delta_names
    }
    return summaries


def budget_check(name, passed, observed, limit=None):
    result = {"name": name, "result": "PASS" if passed else "FAIL", "observed": observed}
    if limit is not None:
        result["limit"] = limit
    return result


def build_report(input_path, run, trials, recovery):
    summary = summarize_metrics(trials)
    worst_skew = summary["steadySubmissionSkewFrames"]["worst"]
    first_p95 = summary["firstSubmittedFrameMs"]["p95"]
    paused_worst = summary["pausedPtsSkewUs"]["worst"]
    checks = [
        budget_check("at_least_30_trials", len(trials) >= 30, len(trials), 30),
        budget_check("sustained_load_at_least_30_minutes", run["sustainedLoadSeconds"] >= 1800, run["sustainedLoadSeconds"], 1800),
        budget_check("first_current_frame_p95_within_1_second", first_p95 <= 1000, first_p95, 1000),
        budget_check("paused_local_and_external_pts_match", paused_worst == 0, paused_worst, 0),
        budget_check("steady_submission_skew_at_most_one_sequence_frame", worst_skew <= 1, worst_skew, 1),
        budget_check("recovery_after_30_minute_session_observed", recovery["observed"], recovery["observed"]),
        budget_check("no_recorded_run_errors", not run["errors"], run["errors"]),
    ]
    passed = all(check["result"] == "PASS" for check in checks)
    source_digest = sha256_file(input_path)
    physical = run["connectionMode"] == "physical"
    return {
        "schemaVersion": 1,
        "sourceManifest": {"name": input_path.name, "sha256": source_digest},
        "run": run,
        "trialCount": len(trials),
        "numericSummary": summary,
        "recoveryAfter30Minutes": recovery,
        "budgetChecks": checks,
        "measurementResult": "PASS" if passed else "FAIL",
        "qualificationStatus": "physical-evidence-review-required" if physical else "simulated-route-only",
        "limitations": [
            "The host tool validates supplied values and evidence-file digests; it cannot authenticate that a device, display, or capture produced them.",
            "A passing budget result does not close G4 or qualify an HDMI, HDR transport, or reference-monitor route.",
        ],
        "trials": trials,
    }


def main():
    parser = argparse.ArgumentParser(description="Validate and aggregate measured EXT-08 external-display trials.")
    parser.add_argument("input", type=Path, help="EXT-08 evidence manifest JSON")
    parser.add_argument("output", type=Path, help="new summary JSON path")
    args = parser.parse_args()
    input_path = args.input.resolve(strict=True)
    output_path = args.output.resolve()
    require(input_path != output_path, "input and output must be different files")
    require(input_path.is_file(), "input must be a file")
    require(not output_path.exists(), f"output already exists: {output_path}")
    require(output_path.parent.is_dir(), f"output directory does not exist: {output_path.parent}")
    try:
        source = json.loads(input_path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as error:
        raise InputError(f"cannot read input JSON: {error}") from error
    source = object_value(source, "manifest")
    require(source.get("schemaVersion") == 1, "manifest.schemaVersion must be 1")
    run = validate_run(source.get("run"), input_path.parent)
    trials_source = array_value(source.get("trials"), "trials")
    require(trials_source, "trials must not be empty")
    trial_ids = set()
    trials = []
    for index, trial_source in enumerate(trials_source):
        trial = validate_trial(trial_source, index, run, input_path.parent)
        require(trial["id"] not in trial_ids, f"duplicate trial id: {trial['id']}")
        trial_ids.add(trial["id"])
        trials.append(trial)
    recovery = validate_recovery(source.get("recoveryAfter30Minutes"), input_path.parent)
    report = build_report(input_path, run, trials, recovery)
    descriptor, temporary_name = tempfile.mkstemp(prefix=f".{output_path.name}.", suffix=".tmp", dir=output_path.parent)
    temporary_path = Path(temporary_name)
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8") as output_file:
            output_file.write(json.dumps(report, indent=2, sort_keys=True) + "\n")
        os.link(temporary_path, output_path)
    finally:
        if temporary_path.exists():
            temporary_path.unlink()
    print(f"EXT-08 measurement result: {report['measurementResult']}")
    print(f"qualification status: {report['qualificationStatus']}")
    print(f"summary: {output_path}")
    return 0 if report["measurementResult"] == "PASS" else 1


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (InputError, OSError) as error:
        print(f"aggregate-ext08-trials: {error}", file=sys.stderr)
        sys.exit(2)
