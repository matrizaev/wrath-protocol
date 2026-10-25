.DEFAULT_GOAL := check
.NOTPARALLEL: check quality
.PHONY: check quality fmt clippy test architecture

check: quality

quality: fmt clippy test

fmt:
	cargo +nightly fmt --all --check

clippy:
	cargo clippy --all-targets --all-features -- -D warnings

test:
	cargo test --all-features

architecture:
	cargo test --test architecture
