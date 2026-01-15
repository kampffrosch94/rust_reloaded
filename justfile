default:
    @just --list

export RUST_BACKTRACE := "1"

[working-directory: 'worker']
watch:
    cargo-watch -x build --clear  -d 0.05

[working-directory: 'host']
run:
    cargo run
