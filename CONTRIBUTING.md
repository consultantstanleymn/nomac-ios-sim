# Contributing

Thank you for helping. nomac is small. Keep changes small.

## Before you start

- Open an issue for large changes.
- nomac does not copy x86Sim code, text or images. Do not add them. x86Sim is GPL-3.0. Link to its docs.
- Do not add Apple files, runtimes, SDKs or screenshots of Apple's home screen.
- Do not add real app names, email addresses, keys or tokens to code, tests, fixtures or screenshots.

## Build and test

```
cd nomac
cargo fmt --check
cargo clippy --locked -- -D warnings
cargo test --locked
```

The tests use a fake x86Sim script and recorded outputs. They need no phone.

## Style

- Write docs in short sentences. Use active voice. Use one term for one thing.
- Every command in the docs must exist. Run `nomac help` to check.
- State numbers with the host and version they came from.
- Do not claim that using Apple files on Linux is allowed.

## Commits and pull requests

- One idea for each pull request.
- Say what you changed and how you tested it.
- By contributing, you agree to license your work under the MIT License.
