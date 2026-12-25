fmt:
    cargo fmt --check

lint:
    cargo clippy --release -- -D warnings

test:
    cargo test --release
