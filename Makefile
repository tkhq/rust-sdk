.PHONY: generate
generate:
	cargo run -p turnkey_codegen
	cargo fmt --
	@$(MAKE) strip-doc file=client/src/generated/google.api.rs
	@$(MAKE) strip-doc file=client/src/generated/google.rpc.rs
	@$(MAKE) strip-doc file=client/src/generated/grpc.gateway.protoc_gen_openapiv2.options.rs

# This is necessary for some google-generated files. They have non-valid comments that rustdoc tries to parse.
strip-doc:
	@echo "Stripping /// doc comments from $(file)..."
	@tmpfile=$$(mktemp) && \
		awk '!/^[[:space:]]*\/{3}/' $(file) > $$tmpfile && \
		mv $$tmpfile $(file)

.PHONY: check-generate
check-generate:
	$(MAKE) generate
	git diff --exit-code
	@if [ -n "$$(git ls-files --others --exclude-standard client/src/generated)" ]; then \
		echo "Untracked generated files found:"; \
		git ls-files --others --exclude-standard client/src/generated; \
		exit 1; \
	fi

.PHONY: fmt
fmt:
	cargo fmt --

CLIPPY_FLAGS := -D warnings
CLIPPY_FLAGS += -D clippy::uninlined_format_args
CLIPPY_FLAGS += -D clippy::single_char_pattern
CLIPPY_FLAGS += -D clippy::needless_raw_string_hashes
CLIPPY_FLAGS += -D clippy::semicolon_if_nothing_returned
CLIPPY_FLAGS += -D clippy::unreadable_literal
CLIPPY_FLAGS += -D clippy::ignored_unit_patterns
CLIPPY_FLAGS += -D clippy::unnested_or_patterns
CLIPPY_FLAGS += -D clippy::default_trait_access
CLIPPY_FLAGS += -D clippy::explicit_iter_loop
CLIPPY_FLAGS += -D clippy::redundant_closure_for_method_calls
CLIPPY_FLAGS += -D clippy::needless_continue
CLIPPY_FLAGS += -D clippy::items_after_statements
CLIPPY_FLAGS += -D clippy::if_not_else
CLIPPY_FLAGS += -D clippy::match_same_arms
CLIPPY_FLAGS += -D clippy::manual_let_else
CLIPPY_FLAGS += -D clippy::single_match_else
CLIPPY_FLAGS += -D clippy::map_unwrap_or
CLIPPY_FLAGS += -D clippy::similar_names
CLIPPY_FLAGS += -D clippy::format_collect
CLIPPY_FLAGS += -D clippy::implicit_clone
CLIPPY_FLAGS += -D clippy::ref_option
CLIPPY_FLAGS += -D clippy::cast_lossless
CLIPPY_FLAGS += -D clippy::struct_field_names
CLIPPY_FLAGS += -D clippy::missing_panics_doc
CLIPPY_FLAGS += -D clippy::missing_errors_doc
CLIPPY_FLAGS += -D clippy::doc_markdown
CLIPPY_FLAGS += -D clippy::duration_suboptimal_units
CLIPPY_FLAGS += -D clippy::unnecessary_trailing_comma
CLIPPY_FLAGS += -D clippy::manual_assert_eq
CLIPPY_FLAGS += -D clippy::nonminimal_bool
CLIPPY_FLAGS += -D clippy::overly_complex_bool_expr
CLIPPY_FLAGS += -D clippy::manual_assert
CLIPPY_FLAGS += -D clippy::assigning_clones
CLIPPY_FLAGS += -D clippy::needless_pass_by_value
CLIPPY_FLAGS += -D clippy::cast_possible_truncation
CLIPPY_FLAGS += -D clippy::cast_possible_wrap
CLIPPY_FLAGS += -D clippy::cast_sign_loss
CLIPPY_FLAGS += -D clippy::unnecessary_debug_formatting
CLIPPY_FLAGS += -D clippy::missing_fields_in_debug
CLIPPY_FLAGS += -D clippy::return_self_not_must_use
CLIPPY_FLAGS += -D clippy::format_push_string
CLIPPY_FLAGS += -D clippy::match_wildcard_for_single_variants

.PHONY: lint
lint:
	# Check formatting
	cargo fmt -- --check
	# Run Clippy
	cargo clippy --all-targets --all-features -- $(CLIPPY_FLAGS)

.PHONY: build
build:
	cargo build --locked

.PHONY: test
test: build
	cargo test
	cargo test -p turnkey_jwt_verify -p turnkey_jwt_profiles --all-features

.PHONY: examples
examples: build
	cargo run -p turnkey_examples --bin whoami
	cargo run -p turnkey_examples --bin sub_organization
	cargo run -p turnkey_examples --bin wallet
	cargo run -p turnkey_examples --bin proofs
