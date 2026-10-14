.DEFAULT_GOAL := check
.NOTPARALLEL: check quality
.PHONY: check quality fmt clippy test doc architecture

check: quality

quality: fmt clippy test doc

fmt:
	cargo +nightly fmt --all --check

clippy:
	cargo clippy --all-targets --all-features -- -D warnings

test:
	cargo test --all-features

doc:
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features

architecture:
	cargo test --test architecture
