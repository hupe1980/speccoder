//! Every supported OpenSpec release: speccoder's parse of the sample change
//! agrees with that release's own JSON. Set `SPECCODER_OPENSPEC_CANDIDATE`
//! to compare a staged capture before promoting it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use speccoder_core::snapshot::Severity;

/// Releases with committed fixtures.
const SUPPORTED: &[&str] = &["1.14.3", "2.3.0"];

fn base() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

const VALIDATION: &str = "validate-change2.json";
const APPLICATION: &str = "instructions-apply-change2.json";

fn reference(dir: &Path, name: &str) -> Result<serde_json::Value, String> {
    let path = dir.join(name);
    let bytes = std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("{}: {error}", path.display()))
}

fn check_references(
    dir: &Path,
    change_dir: &str,
    tasks: &speccoder_core::snapshot::ParsedTasks,
) -> Result<(), String> {
    let validation = reference(dir, VALIDATION)?;
    let application = reference(dir, APPLICATION)?;
    for (name, validate, apply) in [
        (VALIDATION, Some(&validation), None),
        (APPLICATION, None, Some(&application)),
    ] {
        let findings =
            speccoder_openspec::crosscheck::compare(change_dir, Some(tasks), validate, apply);
        if !findings.is_empty() {
            return Err(format!("{}: {findings:?}", dir.join(name).display()));
        }
    }

    Ok(())
}

fn check_listing(dir: &Path) -> Result<(), String> {
    let list = reference(dir, "list.json")?;
    if !matches!(list["changes"].as_array().map(Vec::as_slice), Some([change])
        if change["name"] == "add-farewell-and-locale" && change["completedTasks"] == 1
            && change["totalTasks"] == 4 && change["status"] == "in-progress")
    {
        return Err(format!(
            "{}: expected the four-task sample with one completion",
            dir.join("list.json").display()
        ));
    }
    Ok(())
}

#[test]
fn every_supported_release_agrees_with_speccoders_parse() {
    let roots = std::env::var_os("SPECCODER_OPENSPEC_CANDIDATE").map_or_else(
        || {
            SUPPORTED
                .iter()
                .map(|version| base().join(version))
                .collect()
        },
        |candidate| vec![PathBuf::from(candidate)],
    );
    for dir in roots {
        let v = dir.display();
        // The legacy listing predates this sample change.
        if dir != base().join("1.14.3") {
            check_listing(&dir.join("outputs")).unwrap_or_else(|error| panic!("{error}"));
        }
        let s = speccoder_openspec::inspect(&dir.join("sample"), None)
            .unwrap_or_else(|_| panic!("{v}: no OpenSpec project"));
        let errors: Vec<_> = s
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(errors.is_empty(), "{v}: {errors:?}");
        let f = s.feature.as_ref().unwrap();
        assert_eq!(f.feature.name, "add-farewell-and-locale", "{v}");
        let totals = &f.tasks.as_ref().unwrap().totals;
        assert_eq!(
            (totals.total, totals.done),
            (4, 1),
            "{v}: four-task control"
        );
        check_references(
            &dir.join("outputs"),
            &f.feature.dir,
            f.tasks.as_ref().unwrap(),
        )
        .unwrap_or_else(|error| panic!("{v}: {error}"));
    }
}

#[test]
fn incomplete_or_unrelated_reference_output_cannot_confirm_compatibility() {
    use serde_json::json;
    let dir = base().join(SUPPORTED[0]);
    let snapshot = speccoder_openspec::inspect(&dir.join("sample"), None).unwrap();
    let feature = snapshot.feature.as_ref().unwrap();
    let fixture = tempfile::tempdir().unwrap();
    let check = || {
        check_references(
            fixture.path(),
            &feature.feature.dir,
            feature.tasks.as_ref().unwrap(),
        )
    };
    for name in [VALIDATION, APPLICATION] {
        std::fs::copy(dir.join("outputs").join(name), fixture.path().join(name)).unwrap();
    }
    assert!(check().is_ok());
    for (name, pointer, value) in [
        (VALIDATION, "/items/0/id", json!("unrelated")),
        (VALIDATION, "/items/0/valid", json!(false)),
        (VALIDATION, "/summary/totals/failed", json!(1)),
        (APPLICATION, "/changeName", json!("unrelated")),
        (APPLICATION, "/progress/total", json!(null)),
        (APPLICATION, "/tasks/0/line", json!(77)),
        (APPLICATION, "/tasks/0/done", json!(false)),
    ] {
        let path = fixture.path().join(name);
        let mut data = reference(&dir.join("outputs"), name).unwrap();
        *data.pointer_mut(pointer).unwrap() = value;
        std::fs::write(&path, data.to_string()).unwrap();
        assert!(check().unwrap_err().contains(name), "{pointer}");
        std::fs::copy(dir.join("outputs").join(name), path).unwrap();
    }
    for name in [VALIDATION, APPLICATION] {
        let path = fixture.path().join(name);
        std::fs::write(&path, b"{").unwrap();
        assert!(check().unwrap_err().contains(name));
        std::fs::remove_file(&path).unwrap();
        assert!(check().unwrap_err().contains(name));
        std::fs::copy(dir.join("outputs").join(name), path).unwrap();
    }
}

#[test]
fn the_current_listing_must_describe_the_sample() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("list.json");
    assert!(check_listing(dir.path()).unwrap_err().contains("list.json"));
    let mut list = reference(&base().join("2.3.0/outputs"), "list.json").unwrap();
    list["changes"][0]["completedTasks"] = 0.into();
    std::fs::write(path, list.to_string()).unwrap();
    assert!(check_listing(dir.path()).unwrap_err().contains("list.json"));
}
