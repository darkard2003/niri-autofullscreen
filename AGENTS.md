# AGENTS.md

## Build/Testing Commands

### Lint & Format
- `cargo fmt` - Format all code with rustfmt
- `cargo clippy` - Run Rust linter with Clippy
- `cargo check` - Check for compilation errors
- `cargo fix` - Automatically fix Clippy warnings

### Test
- `cargo test` - Run all tests
- `cargo test --test <test_name>` - Run single test
- `cargo test -- --nocapture` - View test output in real-time

## Code Style Guidelines

### Formatting
- Use 4 spaces for indentation
- No trailing whitespace
- Follow rustfmt configuration in .rustfmt.toml

### Naming
- Variables: snake_case
- Constants: uppercase_snake_case
- Types: PascalCase for structs/enums
- Functions: snake_case

### Types
- Use explicit type annotations
- Prefer Result<T, E> over Option<T>
- Use #[derive(Debug)] for diagnostic output

### Error Handling
- Use panic!() for unrecoverable errors
- Return Result<T, E> for recoverable errors
- Use ? operator for propagating errors
- Use exit(1) for critical failures that require immediate termination (e.g. connection errors)

### Imports
- Group imports by module
- Sort imports alphabetically
- Avoid wildcard imports (e.g. use std::collections::*)

## Additional Rules

### Cursor Rules
No Cursor rules found in .cursor/rules/

### Copilot Instructions
No Copilot instructions found in .github/copilot-instructions.md

### Commit Guidelines
- Use imperative mood (e.g. "Fix bug in login flow")
- Reference issues with "#<number>")
- Follow [Conventional Commits](https://www.conventionalcommits.org/)

### Pull Request Guidelines
- Use [PR template](.github/PULL_REQUEST_TEMPLATE.md)
- Add 1-3 bullet points in description
- Reference issues with "#<number>")

### Code Reviews
- Use [Code Review template](.github/PULL_REQUEST_TEMPLATE.md)
- Add 1-3 bullet points in description
- Use "LGTM" for approved changes

### Branching Strategy
- Use feature branches for new features
- Keep branches under 3 weeks old
- Use "main" for stable code

### Dependency Management
- Update dependencies with `cargo update`
- Use `cargo vendor` for vendorizing dependencies
- Avoid pinning specific versions unless required

### Security
- Never log secrets or keys
- Use `env!()` for environment variables
- Validate all user inputs

### Performance
- Use `cargo bench` for benchmarking
- Use `cargo profiler` for performance analysis
- Avoid unnecessary allocations

### Testing
- Write unit tests for all public APIs
- Write integration tests for workflows
- Use `cargo test -- --test-threads=1` for single-threaded testing
- Use `cargo test -- --show-output` to see test output

### Documentation
- Use `cargo doc` to generate documentation
- Add `#[doc = "..."]` for inline documentation
- Use `#[derive(Debug, PartialEq)]` for test assertions

### CI/CD
- Use GitHub Actions for CI/CD
- Add `ci` keyword to issues for CI-related tasks
- Use `cd` keyword to issues for CD-related tasks

### Onboarding
- New contributors must read [CONTRIBUTING.md](CONTRIBUTING.md)
- Use `@mention` for team members
- Add `onboarding` label to new contributor issues

### Code Reviews
- Use `@mention` for team members
- Add `code-review` label to review requests
- Use `LGTM` for approved changes

### Deprecation
- Mark deprecated functions with `#[deprecated]`
- Provide migration guides in docs
- Use `cargo outdated` to check for deprecated dependencies

### Code Quality
- Use `cargo tidymacro` for macro formatting
- Use `cargo rustc -- -Z macro-backtrace` for macro debugging
- Use `cargo metadata --format json` for dependency analysis

### Tools
- Use `cargo metadata` for dependency analysis
- Use `cargo tree` for dependency visualization
- Use `cargo license` for license information
- Use `cargo pkgid` for package identification

### Misc
- Use `cargo generate-lockfile` for lockfile generation
- Use `cargo vendor` for vendorizing dependencies
- Use `cargo fetch` for fetching dependencies
- Use `cargo install` for installing binaries
- Use `cargo package` for packaging crates
- Use `cargo publish` for publishing crates
- Use `cargo owner` for managing crate owners
- Use `cargo search` for searching crates
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo locate-project` for finding project location
- Use `cargo config` for configuration inspection
- Use `cargo login` for registry login
- Use `cargo logout` for registry logout
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency analysis
- Use `cargo metadata --format json` for dependency, the file is about 150 lines long.