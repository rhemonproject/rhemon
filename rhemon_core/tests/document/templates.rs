// SPDX-License-Identifier: AGPL-3.0-only

use std::{
    fs,
    path::{Path, PathBuf},
};

use rhemon_core::document::{
    Document, DocumentKind, ErrorCode, ValidatedDocument, ValidationLevel,
};
use serde_json::Value;

const TEMPLATE_KEYS: [&str; 7] = [
    "blank",
    "classic",
    "biography",
    "geography",
    "science",
    "history",
    "visual",
];

const TEMPLATE_LANGUAGES: [&str; 2] = ["en", "de"];

fn templates_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../rhemon_app/src/lib/features/studio/templates")
}

fn list_templates() -> Vec<PathBuf> {
    let mut templates: Vec<PathBuf> = fs::read_dir(templates_directory())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    templates.sort();
    templates
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn parse_template(path: &Path) -> ValidatedDocument {
    Document::from_value_with(
        read_json(path),
        DocumentKind::Article,
        ValidationLevel::Draft,
    )
    .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn expected_diagnostics(key: &str) -> Vec<ErrorCode> {
    match key {
        "science" => vec![ErrorCode::InvalidText, ErrorCode::InvalidFormula],
        _ => vec![ErrorCode::InvalidText],
    }
}

fn template_key(path: &Path) -> &str {
    let name = path.file_name().unwrap().to_str().unwrap();
    name.split('.').next().unwrap()
}

#[test]
fn finds_every_template_in_every_language() {
    let mut expected: Vec<PathBuf> = TEMPLATE_KEYS
        .iter()
        .flat_map(|key| {
            TEMPLATE_LANGUAGES
                .iter()
                .map(move |language| templates_directory().join(format!("{key}.{language}.json")))
        })
        .collect();
    expected.sort();

    assert_eq!(list_templates(), expected);
}

#[test]
fn templates_are_canonical_draft_documents() {
    for template in list_templates() {
        let validated = parse_template(&template);

        assert_eq!(
            serde_json::to_value(&validated.document).unwrap(),
            read_json(&template),
            "{} is not in canonical form",
            template.display()
        );
    }
}

#[test]
fn templates_contain_no_unknown_content_media_or_sources() {
    for template in list_templates() {
        let document = parse_template(&template).document;

        assert!(
            document.check_unknown_content(None).is_ok(),
            "{} contains unknown content",
            template.display()
        );
        assert!(
            document
                .nodes()
                .values()
                .all(|node| node.media_references().is_empty()),
            "{} references media",
            template.display()
        );
        assert!(
            document.sources().is_empty(),
            "{} contains sources",
            template.display()
        );
        assert!(
            document.check_canvas_heights(None).is_ok(),
            "{} is too tall",
            template.display()
        );
    }
}

#[test]
fn templates_report_only_their_expected_draft_diagnostics() {
    for template in list_templates() {
        let validated = parse_template(&template);
        let codes: Vec<ErrorCode> = validated
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code)
            .collect();

        assert_eq!(
            codes,
            expected_diagnostics(template_key(&template)),
            "{}",
            template.display()
        );
        let document = &validated.document;
        let title = document.node(document.root()).unwrap().children()[0];
        assert_eq!(
            validated.diagnostics[0].location,
            Some(title),
            "{} should report its blank title first",
            template.display()
        );
        assert!(document.title_text().is_empty());
    }
}

#[test]
fn templates_are_rejected_for_publication_until_titled() {
    for template in list_templates() {
        let error = Document::from_value_with(
            read_json(&template),
            DocumentKind::Article,
            ValidationLevel::Publication,
        )
        .unwrap_err();

        assert_eq!(
            error.code(),
            ErrorCode::InvalidText,
            "{}",
            template.display()
        );
    }
}
