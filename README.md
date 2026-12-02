@'
# HUM Programming Language

**HUM** is a minimalist, bare-metal systems programming language with explicit bus widths (`.b`, `.w`, `.l`), zero hidden allocations, direct memory-mapped I/O, a built-in standalone VM, and a native Motorola 68000 machine-code backend.

## Quick Start

```bash
# Install the `hum` CLI globally
cargo install --path .

# Run the Fibonacci example directly on your host OS
hum run examples/fib.hum

# Or compile to a bare-metal Motorola 68000 binary
hum build examples/fib.hum -o fib.bin --base 0x012000