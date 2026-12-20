# Call a locally generated Forge export from Rust

This example uses the [public synthetic lineup training exercise](https://github.com/BitTrace-AI/forge-community/blob/main/examples/drone-tag/train-lineup-example.py). It is a small stand-alone integration check, not the released game's pilot. No trained graph is included here.

1. Follow the [build guide](https://github.com/BitTrace-AI/forge-community/blob/main/examples/drone-tag/BUILD_GUIDE.md#3-train-the-six-decisions) to generate a fresh public lineup export using the separately installed Forge Windows CPU executable. The existing trainer example uses Python; the application and this caller use Rust.
2. From the repository root, point the example to the resulting `export/inference/c` directory. Use a trusted graph you generated yourself: the example compiles the supplied C code into a local executable.

```powershell
$env:FORGE_GRAPH_C_DIR = 'C:\path\to\your-lineup-run\export\inference\c'
cargo test --locked --manifest-path .\examples\forge-lineup\Cargo.toml
cargo run --locked --manifest-path .\examples\forge-lineup\Cargo.toml -- --self-check
cargo run --locked --manifest-path .\examples\forge-lineup\Cargo.toml -- 0 1 2
cargo run --locked --manifest-path .\examples\forge-lineup\Cargo.toml -- 0 3 2
```

The input is the maximum of three synthetic offsets (each 0 through 5) encoded as one signed 64-bit little-endian value. The small C shim calls the published export ABI and treats a refusal as an error, not a class. The expected check is **216/216** against the known synthetic rule, followed by `READY` and `NOT READY`. The rule is deliberately simple; this shows how to connect a caller to Forge, not that a model is necessary for this toy problem.
