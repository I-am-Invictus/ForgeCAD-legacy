//! Golden solver corpus: known constraint systems with analytically
//! predictable solutions and **exact** DOF assertions (`PHASE_2.md` AC-2.4,
//! `SKETCH_SOLVER.md` §6).
//!
//! Each test builds a small sketch, solves it, and asserts:
//! - the solver **state** (`Solved` / `UnderConstrained(n)` /
//!   `OverConstrained` / `FailedToConverge`),
//! - the **degrees of freedom** exactly,
//! - the **solved geometry** within a tight tolerance (for systems that
//!   drive geometry) or **unchanged** (for systems already at solution).
//!
//! Systems are constructed so their solutions are analytically known; where
//! a solution is sign/branch ambiguous (e.g. a square's mirror image), the
//! test starts in the intended basin and asserts the nearest solution, which
//! is deterministic for the LM solver.

use forge_sketch::{
    Constraint, ConstraintId, ConstraintKind, CurvePoint, Entity, EntityId, EntityKind, PointRef,
    Sketch, SketchPlane, SolverState,
};

const TOL: f64 = 1e-6;

fn pt(x: f64, y: f64) -> Entity {
    Entity::new(EntityKind::Point { x, y }, false)
}

fn line(x1: f64, y1: f64, x2: f64, y2: f64) -> Entity {
    Entity::new(EntityKind::Line { x1, y1, x2, y2 }, false)
}

fn circle(cx: f64, cy: f64, r: f64) -> Entity {
    Entity::new(EntityKind::Circle { cx, cy, r }, false)
}

fn arc(cx: f64, cy: f64, r: f64, start: f64, end: f64) -> Entity {
    Entity::new(
        EntityKind::Arc {
            cx,
            cy,
            r,
            start,
            end,
        },
        false,
    )
}

/// Adds an entity and returns its stable id (avoids use-after-move).
fn add(s: &mut Sketch, e: Entity) -> EntityId {
    let id = e.id;
    s.add_entity(e).unwrap();
    id
}

/// Adds a constraint and returns its stable id.
fn addc(s: &mut Sketch, kind: ConstraintKind) -> ConstraintId {
    let c = Constraint::new(kind);
    let id = c.id;
    s.add_constraint(c).unwrap();
    id
}

fn fix(s: &mut Sketch, id: EntityId) {
    addc(s, ConstraintKind::Fixed { entity: id });
}

fn cref(id: EntityId, which: CurvePoint) -> PointRef {
    PointRef::new(id, which)
}

fn coincident(s: &mut Sketch, a: EntityId, aw: CurvePoint, b: EntityId, bw: CurvePoint) {
    addc(
        s,
        ConstraintKind::Coincident {
            a: cref(a, aw),
            b: cref(b, bw),
        },
    );
}

fn distance(s: &mut Sketch, a: EntityId, aw: CurvePoint, b: EntityId, bw: CurvePoint, value: f64) {
    addc(
        s,
        ConstraintKind::Distance {
            a: cref(a, aw),
            b: cref(b, bw),
            value,
        },
    );
}

fn assert_close(actual: f64, expected: f64, tol: f64, msg: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{msg}: expected {expected}, got {actual} (tol {tol})"
    );
}

fn assert_point_close(p: [f64; 2], expected: [f64; 2], tol: f64, msg: &str) {
    assert_close(p[0], expected[0], tol, &format!("{msg} x"));
    assert_close(p[1], expected[1], tol, &format!("{msg} y"));
}

// ---------------------------------------------------------------------------
// 1. Grounded point: DOF 0, geometry untouched.
// ---------------------------------------------------------------------------
#[test]
fn golden_grounded_point() {
    let mut s = Sketch::new(SketchPlane::Top);
    let p = add(&mut s, pt(3.0, 4.0));
    fix(&mut s, p);
    let report = s.solve().unwrap();
    assert_eq!(report.state, SolverState::Solved);
    assert_eq!(report.dof, 0);
    assert_eq!(report.variables, 0);
    assert_eq!(
        s.entity(p).unwrap().kind,
        EntityKind::Point { x: 3.0, y: 4.0 }
    );
}

// ---------------------------------------------------------------------------
// 2. Free line (no constraints): DOF 4, never "fully constrained".
// ---------------------------------------------------------------------------
#[test]
fn golden_free_line_is_under_constrained() {
    let mut s = Sketch::new(SketchPlane::Top);
    let l = add(&mut s, line(0.0, 0.0, 10.0, 0.0));
    let report = s.solve().unwrap();
    assert_eq!(report.state, SolverState::UnderConstrained(4));
    assert_eq!(report.dof, 4);
    assert_eq!(report.variables, 4);
    assert_eq!(
        s.entity(l).unwrap().kind,
        EntityKind::Line {
            x1: 0.0,
            y1: 0.0,
            x2: 10.0,
            y2: 0.0
        }
    );
}

// ---------------------------------------------------------------------------
// 3. Grounded line: grounding removes all variables → DOF 0.
// ---------------------------------------------------------------------------
#[test]
fn golden_grounded_line() {
    let mut s = Sketch::new(SketchPlane::Top);
    let l = add(&mut s, line(2.0, 3.0, 12.0, 3.0));
    fix(&mut s, l);
    let report = s.solve().unwrap();
    assert_eq!(report.state, SolverState::Solved);
    assert_eq!(report.dof, 0);
    assert_eq!(report.variables, 0);
    assert_eq!(
        s.entity(l).unwrap().kind,
        EntityKind::Line {
            x1: 2.0,
            y1: 3.0,
            x2: 12.0,
            y2: 3.0
        }
    );
}

// ---------------------------------------------------------------------------
// 4. Circle: grounded center + radius drives r from 1 to 7.
// ---------------------------------------------------------------------------
#[test]
fn golden_circle_radius_drives_geometry() {
    let mut s = Sketch::new(SketchPlane::Top);
    let o = add(&mut s, pt(0.0, 0.0));
    let c = add(&mut s, circle(0.0, 0.0, 1.0)); // wrong radius on purpose
    fix(&mut s, o);
    coincident(&mut s, c, CurvePoint::Center, o, CurvePoint::Start);
    addc(
        &mut s,
        ConstraintKind::Radius {
            entity: c,
            value: 7.0,
        },
    );
    let report = s.solve().unwrap();
    assert_eq!(report.state, SolverState::Solved);
    assert_eq!(report.dof, 0);
    match s.entity(c).unwrap().kind {
        EntityKind::Circle { cx, cy, r } => {
            assert_point_close([cx, cy], [0.0, 0.0], TOL, "circle center");
            assert_close(r, 7.0, TOL, "circle radius");
        }
        ref k => panic!("expected circle, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 5. Concentric circles with distinct radii.
// ---------------------------------------------------------------------------
#[test]
fn golden_concentric_circles() {
    let mut s = Sketch::new(SketchPlane::Top);
    let o = add(&mut s, pt(0.0, 0.0));
    let a = add(&mut s, circle(0.0, 0.0, 3.0));
    let b = add(&mut s, circle(0.0, 0.0, 6.0));
    fix(&mut s, o);
    addc(&mut s, ConstraintKind::Concentric { a, b });
    coincident(&mut s, a, CurvePoint::Center, o, CurvePoint::Start);
    addc(
        &mut s,
        ConstraintKind::Radius {
            entity: a,
            value: 3.0,
        },
    );
    addc(
        &mut s,
        ConstraintKind::Radius {
            entity: b,
            value: 6.0,
        },
    );
    let report = s.solve().unwrap();
    assert_eq!(report.state, SolverState::Solved);
    assert_eq!(report.dof, 0);
    for (id, r) in [(a, 3.0), (b, 6.0)] {
        match s.entity(id).unwrap().kind {
            EntityKind::Circle { cx, cy, r: rr } => {
                assert_point_close([cx, cy], [0.0, 0.0], TOL, "center");
                assert_close(rr, r, TOL, "radius");
            }
            ref k => panic!("expected circle, got {k:?}"),
        }
    }
}

// ---------------------------------------------------------------------------
// 6. Angle constraint drives a 45° diagonal (L-shape).
// ---------------------------------------------------------------------------
#[test]
fn golden_angle_drives_diagonal() {
    let mut s = Sketch::new(SketchPlane::Top);
    let o = add(&mut s, pt(0.0, 0.0));
    let horiz = add(&mut s, line(0.0, 0.0, 10.0, 0.0));
    let diag = add(&mut s, line(0.0, 0.0, 7.0, 7.0)); // not quite 45°/length 10
    fix(&mut s, o);
    addc(&mut s, ConstraintKind::Horizontal { line: horiz });
    coincident(&mut s, horiz, CurvePoint::Start, o, CurvePoint::Start);
    coincident(&mut s, diag, CurvePoint::Start, horiz, CurvePoint::Start);
    addc(
        &mut s,
        ConstraintKind::Angle {
            a: horiz,
            b: diag,
            value: std::f64::consts::FRAC_PI_4,
        },
    );
    distance(&mut s, diag, CurvePoint::Start, diag, CurvePoint::End, 10.0);
    distance(
        &mut s,
        horiz,
        CurvePoint::Start,
        horiz,
        CurvePoint::End,
        10.0,
    );
    let report = s.solve().unwrap();
    assert_eq!(
        report.state,
        SolverState::Solved,
        "diagnostics: {:?}",
        report.diagnostics
    );
    assert_eq!(report.dof, 0);
    let d = 10.0 / 2.0f64.sqrt();
    match s.entity(diag).unwrap().kind {
        EntityKind::Line { x1, y1, x2, y2 } => {
            assert_point_close([x1, y1], [0.0, 0.0], TOL, "diag start");
            assert_point_close([x2, y2], [d, d], TOL, "diag end");
        }
        ref k => panic!("expected line, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 7. Triangle with one grounded vertex: honest rotation DOF = 1.
// ---------------------------------------------------------------------------
#[test]
fn golden_triangle_rotation_dof() {
    let mut s = Sketch::new(SketchPlane::Top);
    let h = 5.0 * 3.0f64.sqrt(); // exact height of an equilateral triangle, side 10
    let o = add(&mut s, pt(0.0, 0.0));
    let ab = add(&mut s, line(0.0, 0.0, 10.0, 0.0));
    let bc = add(&mut s, line(10.0, 0.0, 5.0, h));
    let ca = add(&mut s, line(5.0, h, 0.0, 0.0));
    fix(&mut s, o);
    coincident(&mut s, ab, CurvePoint::End, bc, CurvePoint::Start);
    coincident(&mut s, bc, CurvePoint::End, ca, CurvePoint::Start);
    coincident(&mut s, ca, CurvePoint::End, ab, CurvePoint::Start);
    coincident(&mut s, ab, CurvePoint::Start, o, CurvePoint::Start);
    for l in [ab, bc, ca] {
        distance(&mut s, l, CurvePoint::Start, l, CurvePoint::End, 10.0);
    }
    let report = s.solve().unwrap();
    // Grounded vertex removes translation; the triangle can still rotate
    // about it → exactly 1 DOF.
    assert_eq!(report.state, SolverState::UnderConstrained(1));
    assert_eq!(report.dof, 1);
    match s.entity(ca).unwrap().kind {
        EntityKind::Line { x1, y1, .. } => {
            assert_point_close([x1, y1], [5.0, h], 1e-4, "vertex C");
        }
        ref k => panic!("expected line, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 8/9. Fully constrained square (grounded corner, H/V, side lengths).
// ---------------------------------------------------------------------------
struct SquareIds {
    bottom: EntityId,
    right: EntityId,
}

fn build_square() -> (Sketch, SquareIds) {
    let mut s = Sketch::new(SketchPlane::Top);
    let o = add(&mut s, pt(0.0, 0.0));
    let bottom = add(&mut s, line(0.0, 0.0, 10.0, 0.0));
    let right = add(&mut s, line(10.0, 0.0, 10.0, 10.0));
    let top = add(&mut s, line(10.0, 10.0, 0.0, 10.0));
    let left = add(&mut s, line(0.0, 10.0, 0.0, 0.0));
    fix(&mut s, o);
    coincident(&mut s, bottom, CurvePoint::End, right, CurvePoint::Start);
    coincident(&mut s, right, CurvePoint::End, top, CurvePoint::Start);
    coincident(&mut s, top, CurvePoint::End, left, CurvePoint::Start);
    coincident(&mut s, left, CurvePoint::End, bottom, CurvePoint::Start);
    addc(&mut s, ConstraintKind::Horizontal { line: bottom });
    addc(&mut s, ConstraintKind::Horizontal { line: top });
    addc(&mut s, ConstraintKind::Vertical { line: right });
    addc(&mut s, ConstraintKind::Vertical { line: left });
    distance(
        &mut s,
        bottom,
        CurvePoint::Start,
        bottom,
        CurvePoint::End,
        10.0,
    );
    distance(&mut s, left, CurvePoint::Start, left, CurvePoint::End, 10.0);
    coincident(&mut s, bottom, CurvePoint::Start, o, CurvePoint::Start);
    (s, SquareIds { bottom, right })
}

#[test]
fn golden_square_fully_constrained() {
    let (mut s, sq) = build_square();
    let report = s.solve().unwrap();
    assert_eq!(
        report.state,
        SolverState::Solved,
        "diagnostics: {:?}",
        report.diagnostics
    );
    assert_eq!(report.dof, 0);
    assert_eq!(
        report.redundant, 0,
        "a minimal square must not be redundant"
    );
    match s.entity(sq.bottom).unwrap().kind {
        EntityKind::Line { x1, y1, x2, y2 } => {
            assert_point_close([x1, y1], [0.0, 0.0], TOL, "bottom start");
            assert_point_close([x2, y2], [10.0, 0.0], TOL, "bottom end");
        }
        ref k => panic!("expected line, got {k:?}"),
    }
}

#[test]
fn golden_square_converges_from_perturbation() {
    let (mut s, sq) = build_square();
    // Perturb the right edge inward by 0.7mm (same basin: first quadrant).
    {
        let e = s.entity_mut(sq.right).unwrap();
        e.kind = EntityKind::Line {
            x1: 9.3,
            y1: 0.0,
            x2: 9.3,
            y2: 10.0,
        };
    }
    let report = s.solve().unwrap();
    assert_eq!(
        report.state,
        SolverState::Solved,
        "diagnostics: {:?}",
        report.diagnostics
    );
    assert_eq!(report.dof, 0);
    match s.entity(sq.right).unwrap().kind {
        EntityKind::Line { x1, x2, .. } => {
            assert_close(x1, 10.0, 1e-4, "right x1");
            assert_close(x2, 10.0, 1e-4, "right x2");
        }
        ref k => panic!("expected line, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 10. Tangent: circle tangent to a grounded line.
// ---------------------------------------------------------------------------
#[test]
fn golden_tangent_line_circle() {
    let mut s = Sketch::new(SketchPlane::Top);
    let ground = add(&mut s, line(0.0, 0.0, 20.0, 0.0)); // y = 0
    let p = add(&mut s, pt(10.0, 1.0)); // circle center anchor
    let c = add(&mut s, circle(10.0, 1.0, 1.0));
    fix(&mut s, ground);
    fix(&mut s, p);
    coincident(&mut s, c, CurvePoint::Center, p, CurvePoint::Start);
    addc(&mut s, ConstraintKind::Tangent { a: ground, b: c });
    let report = s.solve().unwrap();
    assert_eq!(
        report.state,
        SolverState::Solved,
        "diagnostics: {:?}",
        report.diagnostics
    );
    assert_eq!(report.dof, 0);
    // Center fixed at (10,1); tangent to y=0 → r = 1.
    match s.entity(c).unwrap().kind {
        EntityKind::Circle { cx, cy, r } => {
            assert_point_close([cx, cy], [10.0, 1.0], TOL, "center");
            assert_close(r, 1.0, TOL, "radius = distance to line");
        }
        ref k => panic!("expected circle, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 11. Contradictory: two grounded points forced to two different distances.
// ---------------------------------------------------------------------------
#[test]
fn golden_contradictory_distances() {
    let mut s = Sketch::new(SketchPlane::Top);
    let a = add(&mut s, pt(0.0, 0.0));
    let b = add(&mut s, pt(5.0, 0.0));
    fix(&mut s, a);
    fix(&mut s, b);
    distance(&mut s, a, CurvePoint::Start, b, CurvePoint::Start, 5.0);
    distance(&mut s, a, CurvePoint::Start, b, CurvePoint::Start, 10.0); // contradicts
    let report = s.solve().unwrap();
    assert_eq!(report.state, SolverState::OverConstrained);
    assert!(!report.state.is_geometry_valid());
    assert!(
        !report.conflicting.is_empty(),
        "must identify the contradiction"
    );
}

// ---------------------------------------------------------------------------
// 12. Redundant: a fully constrained square + one dependent dimension.
// ---------------------------------------------------------------------------
#[test]
fn golden_redundant_square() {
    let (mut s, sq) = build_square();
    // The bottom edge is already horizontal with length 10; adding its
    // horizontal projection as a dimension is linearly dependent.
    addc(
        &mut s,
        ConstraintKind::DistanceX {
            a: cref(sq.bottom, CurvePoint::Start),
            b: cref(sq.bottom, CurvePoint::End),
            value: 10.0,
        },
    );
    let report = s.solve().unwrap();
    // Redundant-but-consistent: the sketch is fully determined (dof 0) and
    // solves; the redundancy is reported, not treated as a failure (ADR-0006).
    assert_eq!(
        report.state,
        SolverState::Solved,
        "diagnostics: {:?}",
        report.diagnostics
    );
    assert_eq!(report.dof, 0);
    assert!(report.redundant >= 1, "must detect redundancy");
    assert!(
        report.diagnostics.iter().any(|d| d.contains("redundant")),
        "must surface redundancy in diagnostics"
    );
    // The geometry is still correct.
    match s.entity(sq.bottom).unwrap().kind {
        EntityKind::Line { x1, y1, x2, y2 } => {
            assert_point_close([x1, y1], [0.0, 0.0], TOL, "bottom start");
            assert_point_close([x2, y2], [10.0, 0.0], TOL, "bottom end");
        }
        ref k => panic!("expected line, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 13. Midpoint constraint pulls a free point onto the line's midpoint.
// ---------------------------------------------------------------------------
#[test]
fn golden_midpoint_constraint() {
    let mut s = Sketch::new(SketchPlane::Top);
    let l = add(&mut s, line(0.0, 0.0, 10.0, 0.0));
    let m = add(&mut s, pt(7.0, 3.0)); // off-midpoint on purpose
    fix(&mut s, l);
    addc(
        &mut s,
        ConstraintKind::Midpoint {
            point: cref(m, CurvePoint::Start),
            line: l,
        },
    );
    let report = s.solve().unwrap();
    assert_eq!(
        report.state,
        SolverState::Solved,
        "diagnostics: {:?}",
        report.diagnostics
    );
    assert_eq!(report.dof, 0);
    match s.entity(m).unwrap().kind {
        EntityKind::Point { x, y } => assert_point_close([x, y], [5.0, 0.0], TOL, "midpoint"),
        ref k => panic!("expected point, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 14. Point-on-curve: a free point is pulled onto a grounded circle.
// ---------------------------------------------------------------------------
#[test]
fn golden_point_on_curve() {
    let mut s = Sketch::new(SketchPlane::Top);
    let c = add(&mut s, circle(0.0, 0.0, 5.0));
    let p = add(&mut s, pt(3.0, 3.0)); // not on the circle (|p| ≈ 4.24)
    fix(&mut s, c);
    addc(
        &mut s,
        ConstraintKind::PointOnCurve {
            point: cref(p, CurvePoint::Start),
            curve: c,
        },
    );
    let report = s.solve().unwrap();
    // 2 point vars − 1 equation = 1 DOF (slides along the circle).
    assert_eq!(report.state, SolverState::UnderConstrained(1));
    assert_eq!(report.dof, 1);
    match s.entity(p).unwrap().kind {
        EntityKind::Point { x, y } => {
            let r = (x * x + y * y).sqrt();
            assert_close(r, 5.0, 1e-4, "point radius");
        }
        ref k => panic!("expected point, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 15. Symmetric: two points mirrored about a grounded line.
// ---------------------------------------------------------------------------
#[test]
fn golden_symmetric_points() {
    let mut s = Sketch::new(SketchPlane::Top);
    let mirror = add(&mut s, line(0.0, -10.0, 0.0, 10.0)); // the Y axis
    let a = add(&mut s, pt(-3.0, 2.0));
    let b = add(&mut s, pt(5.0, 5.0)); // wrong; must mirror a → (3, 2)
    fix(&mut s, mirror);
    fix(&mut s, a);
    addc(
        &mut s,
        ConstraintKind::Symmetric {
            p1: cref(a, CurvePoint::Start),
            p2: cref(b, CurvePoint::Start),
            mirror,
        },
    );
    let report = s.solve().unwrap();
    assert_eq!(
        report.state,
        SolverState::Solved,
        "diagnostics: {:?}",
        report.diagnostics
    );
    assert_eq!(report.dof, 0);
    match s.entity(b).unwrap().kind {
        EntityKind::Point { x, y } => assert_point_close([x, y], [3.0, 2.0], TOL, "mirror of a"),
        ref k => panic!("expected point, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 16. Distance point–line: a free point is held at signed distance 5.
// ---------------------------------------------------------------------------
#[test]
fn golden_distance_point_line() {
    let mut s = Sketch::new(SketchPlane::Top);
    let l = add(&mut s, line(0.0, 0.0, 20.0, 0.0)); // y = 0
    let p = add(&mut s, pt(4.0, 8.0)); // too far
    fix(&mut s, l);
    addc(
        &mut s,
        ConstraintKind::DistancePointLine {
            point: cref(p, CurvePoint::Start),
            line: l,
            value: 5.0,
        },
    );
    let report = s.solve().unwrap();
    // 2 point vars − 1 equation = 1 DOF (slides along y = 5).
    assert_eq!(report.state, SolverState::UnderConstrained(1));
    assert_eq!(report.dof, 1);
    match s.entity(p).unwrap().kind {
        EntityKind::Point { x, y } => {
            assert_close(y, 5.0, 1e-4, "signed distance");
            assert_close(x, 4.0, 1e-4, "x preserved (free DOF)");
        }
        ref k => panic!("expected point, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 17. Equal: a free line's length is driven to match a grounded line.
// ---------------------------------------------------------------------------
#[test]
fn golden_equal_lengths() {
    let mut s = Sketch::new(SketchPlane::Top);
    let a = add(&mut s, line(0.0, 0.0, 10.0, 0.0));
    let b = add(&mut s, line(0.0, 5.0, 6.0, 5.0)); // length 6, must become 10
    fix(&mut s, a);
    addc(&mut s, ConstraintKind::Equal { a, b });
    let report = s.solve().unwrap();
    // b has 4 vars, 1 equation → 3 DOF (position + direction slide).
    assert_eq!(report.state, SolverState::UnderConstrained(3));
    assert_eq!(report.dof, 3);
    match s.entity(b).unwrap().kind {
        EntityKind::Line { x1, y1, x2, y2 } => {
            let len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
            assert_close(len, 10.0, 1e-4, "equal length");
        }
        ref k => panic!("expected line, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 18. Arc: grounded center + radius + endpoint pins → DOF 0.
// ---------------------------------------------------------------------------
#[test]
fn golden_arc_fully_constrained() {
    let mut s = Sketch::new(SketchPlane::Top);
    let o = add(&mut s, pt(0.0, 0.0));
    let start = add(&mut s, pt(5.0, 0.0));
    let end = add(&mut s, pt(0.0, 5.0));
    let a = add(&mut s, arc(0.0, 0.0, 1.0, 0.3, 1.0)); // wrong r/angles
    fix(&mut s, o);
    fix(&mut s, start);
    fix(&mut s, end);
    coincident(&mut s, a, CurvePoint::Center, o, CurvePoint::Start);
    coincident(&mut s, a, CurvePoint::Start, start, CurvePoint::Start);
    coincident(&mut s, a, CurvePoint::End, end, CurvePoint::Start);
    addc(
        &mut s,
        ConstraintKind::Radius {
            entity: a,
            value: 5.0,
        },
    );
    let report = s.solve().unwrap();
    assert_eq!(
        report.state,
        SolverState::Solved,
        "diagnostics: {:?}",
        report.diagnostics
    );
    assert_eq!(report.dof, 0);
    // A 3-point arc (+ radius) is naturally over-determined in the
    // (cx, cy, r, start, end) parameterization, yet fully consistent — it
    // must still solve (ADR-0006), with the redundancy surfaced.
    assert!(
        report.redundant >= 1,
        "3-point arc is over-determined but consistent"
    );
    match s.entity(a).unwrap().kind {
        EntityKind::Arc {
            cx,
            cy,
            r,
            start: sa,
            end: ea,
        } => {
            assert_point_close([cx, cy], [0.0, 0.0], TOL, "arc center");
            assert_close(r, 5.0, TOL, "arc radius");
            assert_close(sa, 0.0, TOL, "arc start angle");
            assert_close(ea, std::f64::consts::FRAC_PI_2, TOL, "arc end angle");
        }
        ref k => panic!("expected arc, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 19. Parameter modification: change a dimension value and re-solve.
// ---------------------------------------------------------------------------
#[test]
fn golden_parameter_modification_resolves() {
    let mut s = Sketch::new(SketchPlane::Top);
    let o = add(&mut s, pt(0.0, 0.0));
    let c = add(&mut s, circle(0.0, 0.0, 4.0));
    fix(&mut s, o);
    coincident(&mut s, c, CurvePoint::Center, o, CurvePoint::Start);
    let rid = addc(
        &mut s,
        ConstraintKind::Radius {
            entity: c,
            value: 4.0,
        },
    );
    let report = s.solve().unwrap();
    assert_eq!(report.state, SolverState::Solved);
    // Now change the radius parameter to 9 and re-solve.
    s.set_dimension_value(rid, 9.0).unwrap();
    let report2 = s.solve().unwrap();
    assert_eq!(report2.state, SolverState::Solved);
    assert_eq!(report2.dof, 0);
    match s.entity(c).unwrap().kind {
        EntityKind::Circle { r, .. } => assert_close(r, 9.0, TOL, "updated radius"),
        ref k => panic!("expected circle, got {k:?}"),
    }
}

// ---------------------------------------------------------------------------
// 20. Empty sketch: no geometry, reported honestly.
// ---------------------------------------------------------------------------
#[test]
fn golden_empty_sketch() {
    let mut s = Sketch::new(SketchPlane::Top);
    let report = s.solve().unwrap();
    assert_eq!(report.dof, 0);
    assert_eq!(report.variables, 0);
    assert!(
        report.diagnostics.iter().any(|d| d.contains("no geometry")),
        "empty sketch must be flagged: {:?}",
        report.diagnostics
    );
}
