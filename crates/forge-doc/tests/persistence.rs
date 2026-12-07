//! Persistence round-trip and version-gate integration tests
//! (PHASE_1.md AC-1.4 / AC-1.5 data side; DOCUMENT_MODEL.md §4).

use forge_doc::{
    load, save, BoxParameters, CylinderParameters, Document, SUPPORTED_FORMAT_VERSION,
};

fn rich_document() -> Document {
    let mut doc = Document::new("Round Trip Corpus");
    for n in 1..=2 {
        let studio = doc.add_part_studio(format!("Part Studio {n}"));
        let ps = doc.part_studio_mut(studio).unwrap();
        ps.add_box_feature(BoxParameters {
            size: [2.0 * n as f64, 3.0, 4.0],
            position: [10.0 * n as f64, 5.0, 1.0],
        })
        .unwrap();
        ps.add_cylinder_feature(CylinderParameters {
            radius: 3.0 + n as f64,
            height: 12.0,
            position: [0.0, 20.0 * n as f64, 0.0],
        })
        .unwrap();
        if n == 2 {
            // Delete the first body of studio 2 to prove deletions persist.
            let victim = ps.bodies[0].id;
            ps.remove_body(victim).unwrap();
        }
    }
    doc
}

/// AC-1.4 (data side): save → load preserves every semantic: Part
/// Studios, bodies, feature history, parameters, stable identifiers,
/// ordering.
#[test]
fn round_trip_preserves_document_semantics() {
    let doc = rich_document();
    doc.validate().unwrap();

    let json = save(&doc, "0.1.0", "truck").unwrap();
    let loaded = load(&json).unwrap();

    // Full structural equality (IDs, names, order, parameters).
    assert_eq!(loaded, doc);

    // Explicit semantic checks (belt and braces beyond PartialEq).
    assert_eq!(loaded.id, doc.id);
    assert_eq!(loaded.name, doc.name);
    assert_eq!(loaded.part_studios.len(), 2);
    for (orig, back) in doc.part_studios.iter().zip(&loaded.part_studios) {
        assert_eq!(orig.id, back.id);
        assert_eq!(orig.name, back.name);
        assert_eq!(orig.features.len(), back.features.len());
        assert_eq!(orig.bodies.len(), back.bodies.len());
        for (fo, fb) in orig.features.iter().zip(&back.features) {
            assert_eq!(fo.id, fb.id); // stable feature IDs
            assert_eq!(fo.name, fb.name);
            assert_eq!(fo.kind, fb.kind); // parameters preserved exactly
            assert_eq!(fo.outputs, fb.outputs); // stable body IDs + order
        }
        for (bo, bb) in orig.bodies.iter().zip(&back.bodies) {
            assert_eq!(bo.id, bb.id); // stable body IDs
            assert_eq!(bo.created_by, bb.created_by);
        }
        // History ordering is deterministic and preserved.
        let order_orig: Vec<_> = orig.features.iter().map(|f| f.id).collect();
        let order_back: Vec<_> = back.features.iter().map(|f| f.id).collect();
        assert_eq!(order_orig, order_back);
    }
    loaded.validate().unwrap();
}

/// Round-trip after mutation stays exact (deletion persists).
#[test]
fn round_trip_after_body_deletion() {
    let mut doc = rich_document();
    let studio = doc.part_studios[0].id;
    let victim = doc.part_studio(studio).unwrap().bodies[1].id;
    doc.part_studio_mut(studio)
        .unwrap()
        .remove_body(victim)
        .unwrap();

    let json = save(&doc, "0.1.0", "truck").unwrap();
    let loaded = load(&json).unwrap();
    assert_eq!(loaded, doc);
    assert!(loaded.part_studios[0].bodies.iter().all(|b| b.id != victim));
}

/// AC-1.5: the format version is present in every save.
#[test]
fn format_version_is_present() {
    let doc = rich_document();
    let json = save(&doc, "0.1.0", "truck").unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["format_version"], SUPPORTED_FORMAT_VERSION);
    assert_eq!(value["app_version"], "0.1.0");
    assert_eq!(value["kernel"]["name"], "truck");
}

/// AC-1.5 (negative): a newer format_version fails with a clear,
/// structured error — data is never silently discarded.
#[test]
fn unsupported_newer_version_fails_clearly() {
    let doc = rich_document();
    let mut value: serde_json::Value =
        serde_json::from_str(&save(&doc, "0.1.0", "truck").unwrap()).unwrap();
    value["format_version"] = serde_json::json!(SUPPORTED_FORMAT_VERSION + 1);

    let err = load(&value.to_string()).unwrap_err();
    assert_eq!(err.kind, forge_doc::DocErrorKind::VersionTooNew);
    assert!(
        err.context
            .contains(&format!("{}", SUPPORTED_FORMAT_VERSION + 1)),
        "error must name the offending version: {}",
        err.context
    );
}

/// Malformed input produces structured errors, never panics
/// (ENGINEERING_STANDARDS.md §8).
#[test]
fn malformed_documents_produce_structured_errors() {
    // Not JSON at all.
    let err = load("this is not a document").unwrap_err();
    assert_eq!(err.kind, forge_doc::DocErrorKind::Malformed);

    // Valid JSON, wrong shape.
    let err = load("[]").unwrap_err();
    assert_eq!(err.kind, forge_doc::DocErrorKind::Malformed);

    // Envelope without a document field.
    let err = load(r#"{"format_version": 1, "app_version": "x", "kernel": {"name": "truck"}}"#)
        .unwrap_err();
    assert_eq!(err.kind, forge_doc::DocErrorKind::Malformed);

    // Unknown feature kind (serde rejects unknown enum variants).
    let doc = rich_document();
    let mut value: serde_json::Value =
        serde_json::from_str(&save(&doc, "0.1.0", "truck").unwrap()).unwrap();
    value["document"]["part_studios"][0]["features"][0]["kind"] =
        serde_json::json!({ "Spline": {} });
    let err = load(&value.to_string()).unwrap_err();
    assert_eq!(err.kind, forge_doc::DocErrorKind::Malformed);

    // Structurally fine JSON but invariant violation (dangling output).
    let doc = rich_document();
    let mut value: serde_json::Value =
        serde_json::from_str(&save(&doc, "0.1.0", "truck").unwrap()).unwrap();
    value["document"]["part_studios"][0]["features"][0]["outputs"][0] =
        serde_json::json!(forge_doc::BodyId::new().as_str());
    let err = load(&value.to_string()).unwrap_err();
    assert_eq!(err.kind, forge_doc::DocErrorKind::InvalidDocument);
}
