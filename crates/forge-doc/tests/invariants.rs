//! Document-model invariant tests (PHASE_1.md §3 "Document invariants",
//! AC-1.8). Each test pins one invariant from the phase specification.

use forge_doc::{BodyId, BoxParameters, CylinderParameters, Document, FeatureId, PartStudio};

fn box_at(x: f64) -> BoxParameters {
    BoxParameters {
        size: [2.0, 3.0, 4.0],
        position: [x, 0.0, 0.0],
    }
}

fn cylinder() -> CylinderParameters {
    CylinderParameters {
        radius: 5.0,
        height: 10.0,
        position: [0.0, 0.0, 0.0],
    }
}

/// Two studios with two bodies each: a document with ≥2 Part Studios,
/// each with ≥2 independent bodies (AC-1.1 data side).
fn two_studios_two_bodies() -> Document {
    let mut doc = Document::new("Invariant Corpus");
    for n in 1..=2 {
        let studio = doc.add_part_studio(format!("Part Studio {n}"));
        let ps = doc.part_studio_mut(studio).unwrap();
        ps.add_box_feature(box_at(10.0 * n as f64)).unwrap();
        ps.add_cylinder_feature(cylinder()).unwrap();
    }
    doc
}

/// Invariant 1: a document can contain multiple Part Studios.
#[test]
fn document_contains_multiple_part_studios() {
    let doc = two_studios_two_bodies();
    assert_eq!(doc.part_studios.len(), 2);
    assert_ne!(doc.part_studios[0].id, doc.part_studios[1].id);
    doc.validate().unwrap();
}

/// Invariant 2: each Part Studio has its own feature history.
#[test]
fn each_part_studio_has_its_own_history() {
    let mut doc = two_studios_two_bodies();
    let studio_a = doc.part_studios[0].id;
    let studio_b = doc.part_studios[1].id;
    // Add a third feature to studio A only.
    doc.part_studio_mut(studio_a)
        .unwrap()
        .add_box_feature(box_at(50.0))
        .unwrap();
    let a = doc.part_studio(studio_a).unwrap();
    let b = doc.part_studio(studio_b).unwrap();
    assert_eq!(a.features.len(), 3);
    assert_eq!(b.features.len(), 2);
    // Histories are disjoint: no feature ID appears in both studios.
    for fa in &a.features {
        assert!(b.features.iter().all(|fb| fb.id != fa.id));
    }
}

/// Invariant 3: each Part Studio can contain multiple independent bodies.
#[test]
fn part_studio_contains_multiple_bodies() {
    let doc = two_studios_two_bodies();
    for studio in &doc.part_studios {
        assert_eq!(studio.bodies.len(), 2);
        assert_ne!(studio.bodies[0].id, studio.bodies[1].id);
    }
}

/// Invariant 6 (structural): bodies carry no implicit cross-references.
/// The Body record has exactly id/name/created_by; nothing links bodies
/// to each other, and a body only ever points backwards at its creator.
#[test]
fn bodies_have_no_cross_references() {
    let doc = two_studios_two_bodies();
    for studio in &doc.part_studios {
        for body in &studio.bodies {
            // created_by must point at a feature of the SAME studio.
            assert!(studio.features.iter().any(|f| f.id == body.created_by));
            // And that feature must list this body as an output.
            let creator = studio
                .features
                .iter()
                .find(|f| f.id == body.created_by)
                .unwrap();
            assert!(creator.outputs.contains(&body.id));
            assert_eq!(creator.outputs.len(), 1);
        }
    }
    // Serialized bodies contain no body-to-body reference field.
    for studio in &doc.part_studios {
        for body in &studio.bodies {
            let value = serde_json::to_value(body).unwrap();
            assert_eq!(value.as_object().unwrap().len(), 3);
        }
    }
}

/// Invariant 7: deleting one body does not corrupt or delete unrelated
/// bodies (AC-1.8). The deleted body's creating feature goes with it;
/// everything else — including the other studio — is byte-identical.
#[test]
fn deleting_one_body_leaves_unrelated_bodies_intact() {
    let mut doc = two_studios_two_bodies();
    let before_a = doc.part_studios[0].clone();
    let before_b = doc.part_studios[1].clone();

    let victim = doc.part_studios[0].bodies[0].id;
    doc.part_studios[0].remove_body(victim).unwrap();

    // Studio 0: exactly the victim body and its feature are gone.
    let after_a = &doc.part_studios[0];
    assert_eq!(after_a.bodies.len(), 1);
    assert_eq!(after_a.features.len(), 1);
    assert!(after_a.bodies.iter().all(|b| b.id != victim));
    // The surviving body is unchanged.
    let survivor = before_a.bodies.iter().find(|b| b.id != victim).unwrap();
    assert_eq!(&after_a.bodies[0], survivor);
    // Studio 1 is untouched.
    assert_eq!(&doc.part_studios[1], &before_b);
    doc.validate().unwrap();
}

/// Invariant 8: Part Studios remain independent — removing one leaves
/// the other fully intact.
#[test]
fn part_studios_are_independent() {
    let mut doc = two_studios_two_bodies();
    let keep = doc.part_studios[1].clone();
    let remove_id = doc.part_studios[0].id;
    doc.remove_part_studio(remove_id).unwrap();
    assert_eq!(doc.part_studios.len(), 1);
    assert_eq!(&doc.part_studios[0], &keep);
    doc.validate().unwrap();
    // Unknown studio is a structured error, not a panic.
    assert!(doc.remove_part_studio(remove_id).is_err());
}

/// Invariant 9: history ordering is deterministic and equals insertion
/// order; feature tree order survives a delete in the middle.
#[test]
fn history_order_is_deterministic() {
    let mut studio = PartStudio::new("Part Studio 1");
    let (f1, _) = studio.add_box_feature(box_at(0.0)).unwrap();
    let (f2, _) = studio.add_cylinder_feature(cylinder()).unwrap();
    let (f3, _) = studio.add_box_feature(box_at(20.0)).unwrap();
    let ids: Vec<FeatureId> = studio.features.iter().map(|f| f.id).collect();
    assert_eq!(ids, vec![f1, f2, f3]);
    // Remove the middle feature; relative order of the rest is preserved.
    studio.remove_feature(f2).unwrap();
    let ids: Vec<FeatureId> = studio.features.iter().map(|f| f.id).collect();
    assert_eq!(ids, vec![f1, f3]);
    assert_eq!(studio.bodies.len(), 2);
}

/// Invariant 10 (mutation side): invalid feature parameters are rejected
/// with structured errors and leave the history untouched.
#[test]
fn invalid_parameters_are_structured_errors() {
    let mut studio = PartStudio::new("Part Studio 1");
    let bad = BoxParameters {
        size: [1.0, -2.0, 3.0],
        position: [0.0; 3],
    };
    let err = studio.add_box_feature(bad).unwrap_err();
    assert_eq!(err.kind, forge_doc::DocErrorKind::InvalidDocument);
    assert!(studio.features.is_empty());
    assert!(studio.bodies.is_empty());

    let bad_cyl = CylinderParameters {
        radius: f64::NAN,
        height: 1.0,
        position: [0.0; 3],
    };
    assert!(studio.add_cylinder_feature(bad_cyl).is_err());
    assert!(studio.features.is_empty());
}

/// Invariant 10 (structure side): dangling references in a hand-built
/// document produce structured InvalidDocument errors.
#[test]
fn dangling_references_are_structured_errors() {
    // Feature outputs a body that does not exist.
    let mut studio = PartStudio::new("Part Studio 1");
    studio.add_box_feature(box_at(0.0)).unwrap();
    studio.features[0].outputs[0] = BodyId::new();
    let err = studio.validate().unwrap_err();
    assert_eq!(err.kind, forge_doc::DocErrorKind::InvalidDocument);

    // Body created by a foreign feature.
    let mut studio = PartStudio::new("Part Studio 1");
    studio.add_box_feature(box_at(0.0)).unwrap();
    studio.bodies[0].created_by = FeatureId::new();
    assert!(studio.validate().is_err());

    // Duplicate body IDs.
    let mut studio = PartStudio::new("Part Studio 1");
    let (_, body_a) = studio.add_box_feature(box_at(0.0)).unwrap();
    studio.add_box_feature(box_at(10.0)).unwrap();
    studio.bodies[1].id = body_a;
    assert!(studio.validate().is_err());

    // Document-level: duplicate studio IDs.
    let mut doc = two_studios_two_bodies();
    doc.part_studios[1].id = doc.part_studios[0].id;
    assert!(doc.validate().is_err());
}
