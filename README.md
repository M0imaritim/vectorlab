# VectorLab

A build-first Rust research lab for mathematical foundations, lattice algorithms, and post-quantum cryptography.

## Project identity

VectorLab is a personal learning, research, and engineering portfolio. It explores the mathematics behind modern cryptography, implements mathematical tools in Rust, studies lattice-based post-quantum cryptography, and investigates practical cryptographic integration and migration.

## Learning principles

- Understand the mathematics before implementing an algorithm.
- Derive important results by hand.
- Implement small, testable components in Rust.
- Verify implementations with examples, properties, and test vectors.
- Record experiments so that results can be reproduced.
- Read primary research papers and standards.
- Document assumptions, limitations, and security boundaries.

## Repository map

| Directory | Purpose |
|---|---|
| `curriculum/` | Study chapters, exercises, and assessments |
| `crates/` | Reusable Rust libraries and CLI |
| `experiments/` | Exploratory implementations and experiments |
| `docs/` | Architecture and technical notes |
| `research/` | Paper reviews, assumptions, and open questions |
| `benchmarks/` | Reproducible performance measurements |
| `tests/` | Integration, property, vector, and interoperability tests |
| `fixtures/` | Mathematical and cryptographic test data |

## Getting started

Requirements:
- Stable Rust toolchain
- Cargo
- Git

Run the initial crate tests:

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

The initial workspace contains `vectorlab-core`. Other crate directories are staged for later chapters and will be added to the Cargo workspace as the curriculum reaches them.

## Curriculum

See [`curriculum/vectorlab-curriculum.md`](curriculum/vectorlab-curriculum.md).

Copy the complete curriculum file into that location after downloading it.

## Security and scope

This repository is an educational and research project. Experimental cryptographic code is not production-ready and must not be used to protect real data. Rust memory safety does not, by itself, guarantee cryptographic security, constant-time execution, resistance to side-channel attacks, or standards conformance.

For real cryptographic operations, use maintained implementations and follow applicable standards.

## Current milestone

`v0.1.0` — mathematical foundations: vectors, matrices, tests, and derivation notes.

## License

The intended licensing model is dual MIT / Apache-2.0. Complete and verify the license files before distributing releases.
