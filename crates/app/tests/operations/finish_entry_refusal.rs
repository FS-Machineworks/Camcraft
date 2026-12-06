//! #5618: refused requested finish entries must not populate the cached, postable path.
//! Gate map: covers app::commands (GenerateOperation), app::operation, app::model.
//! Provenance: original half-cylinder fixture scaled from the issue's public synthetic ridge.

use super::*;

fn ridge_mesh() -> camcraft_app::geometry::Mesh {
    use camcraft_app::geometry::{Mesh, Point3, Triangle};
    let mut triangles = Vec::new();
    for i in 0..50 {
        let point = |j: usize, y: f64| {
            let angle = std::f64::consts::PI * j as f64 / 50.0;
            Point3::new(10.0 * angle.cos(), y, 10.0 + 10.0 * angle.sin())
        };
        let (a, b, c, d) = (
            point(i, -10.0),
            point(i, 10.0),
            point(i + 1, 10.0),
            point(i + 1, -10.0),
        );
        triangles.extend([Triangle::new(a, b, c), Triangle::new(a, c, d)]);
        triangles.push(Triangle::new(Point3::new(0.0, -10.0, 10.0), a, d));
        triangles.push(Triangle::new(Point3::new(0.0, 10.0, 10.0), c, b));
    }
    let (a, b, c, d) = (
        Point3::new(-10.0, -10.0, 10.0),
        Point3::new(-10.0, 10.0, 10.0),
        Point3::new(10.0, 10.0, 10.0),
        Point3::new(10.0, -10.0, 10.0),
    );
    triangles.extend([Triangle::new(a, b, c), Triangle::new(a, c, d)]);
    Mesh::from_facets(triangles)
}

#[test]
fn refused_requested_finish_ramp_cannot_become_a_cached_toolpath() {
    let world = new_world();
    let mut history = History::default();
    box_stock(&world, &mut history, 40.0, 40.0, 25.0);
    add_tool(&world, &mut history, "BN-0600");
    history.execute(&world, ImportModel::from_mesh("ridge", ridge_mesh()));
    let mut params = finish_params(20.5, 10.5, 0.025);
    if let OpParams::Finish3D {
        pattern,
        stepover,
        clearance_z,
        retract_z,
        feed,
        plunge_feed,
        ramp,
        entry_ramp,
        ramp_angle,
        gap_link,
        ..
    } = &mut params
    {
        *pattern = camcraft_app::finishing3d::FinishPattern::Parallel;
        *stepover = Some(0.25);
        *clearance_z = Height::fixed(30.0);
        *retract_z = Some(Height::fixed(22.5));
        *feed = 2000.0;
        *plunge_feed = 600.0;
        *ramp = true;
        *entry_ramp = true;
        *ramp_angle = 15.0;
        *gap_link = camcraft_app::finishing3d::GapLink::Straight;
    }
    history.execute(
        &world,
        CreateOperation::new(
            &world,
            "ridge-finish",
            "BN-0600",
            SrcRef::Entity("ridge".into()),
            params,
        )
        .expect("create requested-ramp finish"),
    );
    let error = match GenerateOperation::new(&world, "ridge-finish") {
        Err(error) => error,
        Ok(_) => {
            panic!("a refused requested ramp must stop generation before a path can be cached")
        }
    };
    let message = error.to_string();
    assert!(
        message.contains("ramp entry") && message.contains("refused"),
        "named entry refusal: {message}"
    );
    assert!(
        cache(&world, "ridge-finish").is_none(),
        "refused generation must not expose a cached toolpath"
    );
}
