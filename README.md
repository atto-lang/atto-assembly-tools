# AttoAssembly Developer Tools

Command-line and developer tooling for creating, inspecting,
validating, linking and AOT-compiling AttoAssembly modules.

## Proposed tools

| Tool | Responsibility |
| --- | --- |
| atto-as | Assemble textual AttoAssembly into binary modules |
| atto-dis | Disassemble binary modules |
| atto-asm-validate | Validate untrusted modules |
| atto-asm-inspect | Inspect sections, types and metadata |
| atto-asm-link | Link modules and libraries |
| atto-asm-aot | Compile modules into native artifacts |
| atto-asm-verify | Inspect and validate proof receipts |
| atto-asm-diff | Compare modules and ABI compatibility |
| atto-asm-fmt | Format textual AttoAssembly |
| atto-asm-bench | Benchmark compilation and native execution |

All command names are provisional.

## Example intended workflow

    atto-as example.atasm -o example.atab

    atto-asm-validate example.atab

    atto-asm-inspect example.atab

    atto-asm-aot example.atab \
        --backend cranelift \
        --target x86_64-unknown-linux-gnu \
        -o example.o

The commands above describe the intended interface and are not
currently implemented.

## Objectives

- Stable and scriptable command-line interfaces.
- Structured JSON diagnostics.
- Deterministic artifact inspection.
- Human-readable disassembly.
- ABI compatibility reporting.
- Integration with Zed-Pkg.
- Integration with Atto Studio.
- Integration with CI/CD pipelines.
- Reproducible build support.

## Policies

- Rust-first implementation.
- No Python implementation code.
- No interpreter.
- No mandatory JIT.
- Never execute an unvalidated untrusted artifact.
- Fail closed on unsupported module versions.

## References

- https://github.com/atto-lang/atto-assembly
- https://github.com/atto-lang/atto-assembly.rs
- https://github.com/atto-lang/atto-assembly-validator.rs
- https://github.com/atto-lang/atto-assembly-aot.cranelift
- https://github.com/atto-lang/atto-assembly-aot.llvm

## Status

Initial tooling implementation planned.
