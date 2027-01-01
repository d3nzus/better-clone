# Contributing to postclone

Thank you for your interest in contributing to **postclone**! Contributions of all kinds are welcome, whether it's fixing a bug, improving blueprint parsing, adding executor steps, or improving documentation.

## Getting Started

### 1. Fork the Repository

Fork the [postclone](https://github.com/d3nzus/postclone) repository to your own GitHub account.

Then clone your fork:

```bash
git clone https://github.com/<your-username>/postclone
cd postclone
```

### 2. Create a Branch

Create a separate branch for your changes. Avoid making changes directly on `main`.

```bash
git checkout -b feature/my-feature
```

Use a descriptive branch name, such as:

```text
feature/copy-file-step
fix/repo-link-validation
docs/update-blueprint-example
```

### 3. Make Your Changes

Make your changes and test them locally before submitting them. Keep changes focused on the purpose of your branch.

Run the same checks used by CI:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

You can run the tool locally with:

```bash
cargo run -- https://github.com/owner/repo
```

If you add or change a blueprint step type, update the parser, tests, [`docs/blueprints.md`](docs/blueprints.md), and `tests/sample_blueprint.toml` as needed.

### 4. Commit Your Changes

Commit your changes with a clear commit message. Conventional-style prefixes like `feat:`, `fix:`, `docs:`, and `meta:` are appreciated:

```bash
git add <files>
git commit -m "feat: add copy_file execution"
```

### 5. Push to Your Fork

Push your branch to your fork:

```bash
git push origin feature/my-feature
```

Your changes should be pushed to **your fork**, not directly to the main `postclone` repository.

### 6. Open a Pull Request

On GitHub, open a **Pull Request** from your fork and branch to the `main` branch of `postclone`.

In your pull request, briefly describe:

* What you changed
* Why you changed it
* Any relevant issues or discussions
* How you tested your changes

## Reporting Issues

Found a bug or have an idea for postclone? Open an issue on the repository.

When reporting a bug, include:

* A description of the problem
* The repository link or blueprint used
* Steps to reproduce it
* Expected behavior
* Actual behavior
* Relevant error messages or command output

## Code of Conduct

Please be respectful and constructive when contributing. `postclone` is an open-source project, and everyone should be able to participate in a welcoming environment. See [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) for the full expectations and enforcement process.

Thank you for helping make **postclone** better!
