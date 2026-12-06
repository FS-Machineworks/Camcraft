//! THROWAWAY (#5887 screenshots): not committed.
use super::*;
use crate::state::UiTarget;

fn out() -> std::path::PathBuf {
    std::env::var_os("CAMCRAFT_SHOTS_OUT").map(std::path::PathBuf::from).expect("CAMCRAFT_SHOTS_OUT")
}

#[test]
fn shot_5887() {
    let _gpu = super::super::gpu_test_lock::gpu_guard();
    let _g = snapshot_guard();
    let dir = out();
    std::fs::create_dir_all(&dir).expect("dir");
    for theme in ["dark", "light"] {
        for width in [1366.0_f32, 1024.0] {
            let mut h = Harness::builder()
                .with_size(Vec2::new(width, 768.0))
                .with_pixels_per_point(1.0)
                .with_accessibility_check(false)
                .build_ui_state(frame, ShellUi::seeded());
            let t = if theme == "light" { ThemeRef::Named("light".to_owned()) } else { ThemeRef::Dark };
            theme_set(&h.state_mut().state.world, &t);
            h.run_steps(4);
            crate::actions::target(&mut h.state_mut().state, UiTarget::Operation("Contour1".into()));
            h.run_steps(4);
            let (tx, rx) = std::sync::mpsc::channel();
            h.state_mut().state.gen_jobs.run_with("Contour1", rx);
            h.run_steps(1);
            let err = camcraft_app::commands::CommandError::Machining("Contour1: the tool does not fit the corner R2.0".into());
            assert!(tx.send(Err(err)).is_ok());
            h.run_steps(5);
            println!("READING5887 {theme} {width} status={:?}", h.state().state.status);
            let img = h.render().expect("render");
            img.save(dir.join(format!("failed-{theme}-{}.png", width as u32))).expect("save");
        }
    }
}
