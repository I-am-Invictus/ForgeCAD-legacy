//! Phase 0 demonstration harness: runs the full analytic slice natively
//! and prints measured values vs. expectations. Exit code 0 iff every
//! analytic check passes.

use forge_demo::{run_booleans, run_box, run_error_demo, run_extrude, run_tessellate};
use forge_kernel::{GeometryKernel, Vector3};
use forge_kernel_truck::TruckKernel;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut kernel = TruckKernel::new();
    let mut all_ok = true;

    println!("forge-demo — Phase 0 slice (kernel: {})", kernel.name());

    // 1. B-rep box: 2×3×4 → V=24 mm³, A=52 mm², 6 faces.
    let box_demo = run_box(&mut kernel, Vector3::new(2.0, 3.0, 4.0)).expect("box creation failed");
    let ok = close(box_demo.volume, 24.0) && close(box_demo.area, 52.0) && box_demo.faces == 6;
    all_ok &= ok;
    println!(
        "box 2x3x4:           V={:.6} (expect 24)  A={:.6} (expect 52)  faces={} edges={}  [{:?}] {}",
        box_demo.volume, box_demo.area, box_demo.faces, box_demo.edges, box_demo.elapsed, mark(ok)
    );

    // 2. Extrusion: 4×3 rectangle extruded 5 mm → V=60 mm³, A=94 mm².
    let extrude = run_extrude(&mut kernel, 4.0, 3.0, 5.0).expect("extrusion failed");
    let ok = close(extrude.volume, 60.0) && close(extrude.area, 94.0);
    all_ok &= ok;
    println!(
        "extrude 4x3 by 5:    V={:.6} (expect 60)  A={:.6} (expect 94)  [{:?}] {}",
        extrude.volume,
        extrude.area,
        extrude.elapsed,
        mark(ok)
    );

    // 3. Booleans: two overlapping 10³ boxes offset by 5 mm on each axis.
    let booleans = run_booleans(&mut kernel, 10.0, 5.0).expect("boolean setup failed");
    let ok_u = close(booleans.union_volume, 1875.0);
    let ok_d = close(booleans.difference_volume, 875.0);
    let ok_i = close(booleans.intersection_volume, 125.0);
    all_ok &= ok_u && ok_d && ok_i;
    println!(
        "union 10^3+10^3:     V={:.6} (expect 1875)  {}",
        booleans.union_volume,
        mark(ok_u)
    );
    println!(
        "difference a-b:      V={:.6} (expect 875)   [{:?}] {}",
        booleans.difference_volume,
        booleans.elapsed,
        mark(ok_d && ok_i)
    );
    println!(
        "intersection a∩b:    V={:.6} (expect 125)",
        booleans.intersection_volume
    );

    // 4. Tessellation of the box at 0.01 mm deflection.
    let mesh = run_tessellate(&kernel, box_demo.handle, 0.01).expect("tessellation failed");
    let ok = mesh.is_valid() && mesh.triangle_count() == 12;
    all_ok &= ok;
    println!(
        "tessellate box:      {} triangles, valid={} {}",
        mesh.triangle_count(),
        mesh.is_valid(),
        mark(ok)
    );

    // 5. Structured error propagation.
    let errors = run_error_demo(&mut kernel);
    let ok = errors.len() == 5 && errors.iter().all(|e| !e.context.is_empty());
    all_ok &= ok;
    println!(
        "error demo:          {} structured errors {}",
        errors.len(),
        mark(ok)
    );
    for e in &errors {
        println!("  {e}");
    }

    println!(
        "{}",
        if all_ok {
            "ALL CHECKS PASSED"
        } else {
            "CHECKS FAILED"
        }
    );
    if all_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn close(measured: f64, expected: f64) -> bool {
    (measured - expected).abs() <= 1e-6 * expected.abs().max(1.0)
}

fn mark(ok: bool) -> &'static str {
    if ok {
        "PASS"
    } else {
        "FAIL"
    }
}
