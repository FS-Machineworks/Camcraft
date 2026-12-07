set -x
cargo clippy -p camcraft-ui -p camcraft-app --all-targets -- -D warnings || exit 1
cargo test -p camcraft-ui --lib display_menu || exit 1
cargo test -p camcraft-ui --lib layout_window_display_menu || exit 1
cargo xtask gate quick || exit 1
cargo xtask gate light --base origin/main || exit 1
