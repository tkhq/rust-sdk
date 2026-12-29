# AGENTS.md

Default guidance for coding-agent runs in this repository.

## Agent skills

- `skills/` holds agent skills in the open Agent Skills format (SKILL.md plus
  `references/`). They are embedded into the binary and installed into a
  skills directory by `tvc skills save`, so the skill a user has always
  documents the CLI at their installed version. If you are *using* the tvc
  CLI rather than developing it, install the skill with `tvc skills save` and
  follow it.
- When changing the CLI surface or behavior — commands, flags, outcome
  `reason`s, error `code`s, output fields — update `skills/tvc-deployments/`
  in the same change. The skill is user-facing documentation of exactly this
  crate; letting it drift defeats the version pinning.
- `SKILL.md` has a "Known gaps in the CLI" section listing commands, flags,
  and backend behaviors that do not exist yet. A change that closes one of
  them (adds the command or flag, or fixes the quirk) deletes that bullet and
  bumps the version the section says it was verified against, in the same PR.
  Never leave a gap documented after the CLI has closed it.
- A new file under `skills/` must also be registered in `EMBEDDED_SKILL_FILES`
  (`src/commands/skills/save.rs`); a unit test enforces parity with the
  on-disk tree. `evals/` directories are deliberately excluded from embedding.

## Coding style

- Prefer raw string literals over escaped quotation marks (`\"`) or escaped
  newlines (`\n`) for any nontrivial string or multi-line output (e.g.
  `human_message` bodies, help text, JSON fixtures, test goldens). Write
  `r"..."`, and add hashes only when the text contains a quotation mark: Clippy's
  `needless_raw_string_hashes` rejects hashes the text does not need. Lay the text
  out on real lines so it reads as it renders. If a line ends in significant
  trailing whitespace, still use a raw literal but add a comment noting the
  trailing whitespace so editors/formatters don't silently strip it.
- Prefer moving owned values over cloning them. If you already own a value and
  this is its last use (e.g. building the return value at the end of a
  function), move it out — use `.into_iter()` or partial field moves instead of
  `.clone()`. Clippy's `needless_pass_by_value` catches only an owned parameter
  that the function never moves. If it fires because you cloned the parameter,
  move the value instead of changing the parameter to `&T`.
- Don't hide clones inside functions. A function or `From`/`TryFrom` impl should
  take an owned value (`T`, not `&T`) rather than clone internally; prefer
  `From<T>` over `From<&T>`. When a clone is genuinely needed, make it explicit
  at the call site — e.g. `value.clone().into()` or
  `items.iter().cloned().map(Into::into)`.
- Prefer short (imported) names over fully-qualified paths. Add a `use` and
  write `impl Display for Foo { fn fmt(&self, f: &mut Formatter<'_>) … }` rather
  than `impl std::fmt::Display for Foo { … std::fmt::Formatter … }`. Only keep a
  longer/module-qualified form when it disambiguates from another in-scope name —
  e.g. `fmt::Result` stays qualified (via `use std::fmt::{self, Display, Formatter}`)
  so it doesn't collide with `anyhow::Result`, and `std::fmt::Write` may need
  `as _` where `std::io::Write` is also in scope.
- In doc comments and module docs, describe responsibilities, contracts, and
  relationships without naming specific source files or inventorying current
  consumers. File paths and call-site lists go stale when code moves. When a
  relationship matters, prefer Rustdoc intra-doc links to stable items (for
  example, [`ErrorCode`] or [`crate::errors::classify`]) and describe other
  participants by their role, such as "the CLI output layer" or "callers."
  Reference an exact path only when the path itself is part of an operational
  or compatibility contract (for example, a user-facing config location or
  migration input), or when no stable symbol exists.
- When converting from an external/generated type (e.g. the API's `TvcApp`,
  `TvcDeployment`, `AppStatus`) into one of our own structs, destructure it
  exhaustively — `let Foo { a, b, c: _ } = value;` with no trailing `..` —
  rather than reading fields with `value.a`. Bind the fields you use and
  `_`-bind the ones you don't. This way, when the upstream type gains a field, the destructure
  fails to compile and forces a deliberate decision about whether the new field
  belongs in our output — instead of it being silently dropped. Skip this only
  where it adds noise for no value, e.g. reading one or two fields off a large
  API response result.
- In `tracing` calls, use field shorthand when the variable name matches the
  field name — `%value` for `Display`, `?value` for `Debug` — rather than
  `value = %value`. Prefer `#[instrument]` on functions over manually built
  spans: it captures arguments, propagates async context, and keeps the
  function body clean. Use `#[instrument(skip(arg))]` for noisy or sensitive
  arguments and `#[instrument(level = "debug", ret, err)]` when return or
  error logging helps.

## CLI boundaries

- Use Clap field types, defaults, value parsers, argument groups, and conflicts
  to enforce CLI invariants during parsing instead of recreating the same
  validation in command execution.
- Keep fields on Clap `Args` structs private unless another construction path is
  intentional. Downstream functions should accept validated domain inputs, not
  a publicly constructible bag of CLI options.
- Reject incompatibilities that can be determined from parsed CLI arguments
  immediately after parsing, before loading configuration or credentials,
  authenticating, signing, or making network requests. If validation requires
  configuration, load only the configuration needed for that validation first.

## Types and data flow

- Prefer types that cannot represent invalid state combinations. Use enums,
  domain wrappers, and private constructors to encode mutually exclusive
  choices and required relationships.
- Keep each identity or decision in one authoritative place. Do not duplicate
  values across related structs when they could diverge.
- Parse identifiers whose domain contract guarantees a specific format into the
  corresponding domain type, such as `Uuid`, at CLI, config, and API boundaries.
  Do not assume that every field named `*_id` is a UUID; preserve opaque or
  forward-compatible identifiers as strings or dedicated domain wrappers.
  Compare typed values internally and convert them to strings only when an
  external wire type requires it.
- Parse, don't validate: run the fallible check once, at the boundary, and
  return a narrow domain type that carries the proof. Downstream code takes
  that type and transforms it infallibly instead of repeating the check deeper
  in the call stack. Watch for validation disguised as parsing: before writing
  a function named `is_*`/`check_*`/`verify_*`/`validate_*`, or one that
  inspects data and returns `bool` or `Result<(), E>`, ask where the proof
  goes — if callers continue with the same type they passed in, that is
  validation; return the parsed type instead. `Result<(), E>` is the usual
  disguise: it reads as parsing because it is fallible, but the unit return
  discards the evidence.
- Prefer infallible constructors. A constructor assembles an already-valid
  value; it does not acquire what it needs. Do fallible acquisition — loading
  config, resolving addresses, opening handles, fetching credentials — before
  construction and pass the finished dependencies in, concentrating failure
  handling at the wiring layer. Reserve a fallible constructor for a type
  that exists to hold a live, long-lived resource, where constructing and
  connecting are genuinely the same operation.
- Keep call stacks flat. Default to inlining one-use helpers — a let-bound
  block (`let approved = { … };`) names the result without adding a
  signature. A helper must earn its boundary: actual repeated callers
  (extract on the third occurrence, not in anticipation of reuse), a
  genuinely generic unit, or an intentional `pub` surface. Clippy's
  `needless_pass_by_value` rejects a helper that takes ownership and only
  reads the value. When the helper does consume the value, a `.clone()` added
  only to satisfy its signature means the boundary is wrong — dissolve the
  helper rather than pay the clone.
- Match enums exhaustively when variants require distinct behavior. Clippy's
  `match_wildcard_for_single_variants` rejects a wildcard that covers exactly
  one remaining variant, except on an upstream `#[non_exhaustive]` enum. Use
  any other wildcard only when all current and future non-target variants are
  intentionally handled alike.

## I/O, errors, and compatibility

- Before inserting API, manifest, config, argument, or path values into a human
  layout, use `TerminalText(&value).single_line()`. It escapes controls,
  including newlines and tabs, and adds a warning when controls are present.
  This prevents data fields from forging rows or prompts in a review.
- Use `TerminalText(value)` for complete human presentation whose newlines and
  tabs are intentional. The output shell, shell macros, and shared prompts
  already provide terminal protection; prefer them over writing to a `stdout()`
  or `stderr()` handle. The crate roots deny `print_stdout` and `print_stderr`,
  which reject the print macros but not writes to a handle.
  The shell preserves layout whitespace, so escape individual data fields with
  `single_line()` before interpolation. Add trusted styling after escaping data.
- Escape only for display. Keep original values for validation, hashing,
  signing, API requests, and files. Emit structured JSON through `Shell::emit`,
  which uses JSON escapes; never serialize `TerminalText` display strings as data.
- Perform config loading, authentication, and network work only on paths that
  require them. Explicit or offline inputs must not depend on unrelated config
  being present or well-formed.
- Use the `Config` passed to `Run` and persist changes with `Config::save()` so
  command code leaves config file I/O to the configuration module.
- Treat serialized TOML and JSON shapes as compatibility boundaries. Keep
  runtime types distinct from persisted schemas when a migration needs
  different fields, and make migration timing and write-back behavior explicit.
- Keep missing data distinct from malformed data. Default only for intentional
  absence; surface malformed persisted or API values with the field, path, and
  operation needed to diagnose them.
- Prefer typed errors when callers need to make recovery decisions. Add
  user-facing remediation at the command layer instead of embedding a specific
  CLI command in reusable helpers.
- Preserve typed errors through `anyhow` chains so machine classification can
  downcast them. Add operation and identifier context with `.context()` or
  `.with_context()`; do not stringify an error with `anyhow!("{error}")`,
  `bail!("{error}")`, or a formatting-only `map_err`, because that discards its
  type and source chain.
- Use `MissingResource::new` only when a lookup request succeeded but its
  decoded response omitted the expected resource, such as an optional payload
  being `None`. This means callers should verify or re-resolve the identifier
  or prerequisite state; it does not imply that blindly retrying the same
  lookup will help. Pass a stable resource noun and the most actionable
  identifier, for example `MissingResource::new("deployment", deployment_id)`.
  Do not use `MissingResource` for unsuccessful HTTP responses; propagate the
  typed `TurnkeyClientError` so its status and response body remain available.
- Do not assign `ErrorCode` values in command code. Preserve or introduce a
  typed error and let `crate::errors::classify` own the mapping. Classify new
  upstream error variants explicitly rather than adding a wildcard fallback.
- Do not render runtime errors at call sites. Pass the `anyhow::Error` to the
  output boundary so human and JSON modes use the same chain rendering,
  truncation, classification, and HTTP-status behavior.
- Prefer `thiserror` derives for error types whose `Display` is a straightforward
  field-formatting template. Reserve manual `Display` and `Error`
  implementations for behavior the derive cannot express clearly.
- Implement `Display` for domain values used in user-facing errors rather than
  hard-coding their variants at call sites.

## Tests and verification

- Prefer complete structural equality when the complete value or serialized
  shape is the contract. Use focused field or predicate assertions when a test
  deliberately covers only one property and unrelated fields are outside its
  scope; avoid substring assertions when an exact structured representation is
  available. Use test-only `Debug` and `PartialEq` derives when those traits
  should not expand the release API.
- Avoid `unreachable!()` in tests; use exact equality, pattern assertions, or a
  descriptive failure.
- Don't write table tests: a loop over a hand-written list of cases inside one
  `#[test]`. Give each case its own named test, so a failure names the case
  and does not hide the cases after it.
- Test CLI parsing for the defaults, conflicts, and typed values that form part
  of our interface. Avoid duplicating Clap's validation as deeper command
  validation tests.
- Test migrations and serialized compatibility by parsing the complete output
  into the target schema and comparing it with a complete expected value.
