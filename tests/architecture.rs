//! The layer rules, checked on every test run instead of trusted to review.

use std::fs;
use std::path::{Path, PathBuf};

const OUTER_LAYERS: [&str; 3] = ["::application::", "::infrastructure::", "::interfaces::"];

#[test]
fn domain_and_application_never_touch_the_framework() {
    let offenders: Vec<_> = sources()
        .into_iter()
        .filter(|path| is_in_layer(path, "domain") || is_in_layer(path, "application"))
        .filter(|path| is_production_code(path))
        .filter(|path| fs::read_to_string(path).unwrap().contains("laravel"))
        .collect();

    assert!(offenders.is_empty(), "these files use the framework: {offenders:#?}");
}

#[test]
fn the_domain_depends_on_nothing_outside_it() {
    let offenders: Vec<_> = sources()
        .into_iter()
        .filter(|path| is_in_layer(path, "domain") && is_production_code(path))
        .filter(|path| {
            let source = fs::read_to_string(path).unwrap();

            OUTER_LAYERS.iter().any(|layer| source.contains(layer))
        })
        .collect();

    assert!(offenders.is_empty(), "these domain files reach outward: {offenders:#?}");
}

fn sources() -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);

    files
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();

        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

fn is_in_layer(path: &Path, layer: &str) -> bool {
    path.components().any(|component| component.as_os_str() == layer)
}

fn is_production_code(path: &Path) -> bool {
    !path.components().any(|component| component.as_os_str() == "tests")
}
