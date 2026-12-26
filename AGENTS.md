# AGENTS.md

Instructions for AI coding agents working in this repository.

## Rules for everyone

AI tools are welcome for exploring the codebase, drafting changes, and writing tests. The person you're working for is responsible for the result.

- **Add tests** for bug fixes and new behavior, and run them before handing the change back.

## Rules for external contributors

These apply to external contributors working from a fork.

- **The person must understand and review everything** before it is submitted, including pull requests, issues, and discussions.
- **The person must understand and review the pull request description** and make sure it accurately describes the change.
- **Keep the change scoped** to the problem being solved. No drive-by refactors, formatting changes, or unrelated fixes.
- **Make sure there is an issue or discussion first.** Bug fixes need an open issue, and features need an agreed-upon request in [Discussions](https://github.com/resend/resend-rust/discussions/categories/ideas). If neither exists, tell the person to open one before writing code.
- **Don't mass-submit low-quality pull requests.** We treat that as spam and may close them and block the account.

## Before handing the change back

Run these from the repository root and fix what fails:

```sh
cargo fmt --check
cargo clippy --all-targets -- -Dwarnings
cargo clippy --all-targets --no-default-features --features rustls-tls -- -Dwarnings
cargo clippy --all-targets --features reqwest-middleware -- -Dwarnings
cargo clippy --all-targets --features blocking -- -Dwarnings
cargo test
```

The tests call the Resend API and need `RESEND_API_KEY`. Ask the person before you run them.

## Pull request title

Titles follow `<type>(<scope>): <message>`, where type is `feat`, `fix`, `chore`, or `refactor`, the scope is optional, and the message starts lowercase. For example: `fix(domains): deserialize DomainClaimRecordType::TXT as TXT`.
