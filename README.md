# Immolate
An OpenCL seed searcher for Balatro.

## Getting Started
Please visit the [Getting Started](docs/getting_started.md) page in the documentation for tips on how to get started. If you are running into issues, please check the [Troubleshooting](docs/troubleshooting.md) page.

## Building and running from scratch (not recommended)

### Windows
Install cmake:
`winget install --id Kitware.CMake`

Install Visual Studio 2022 Build Tools:
`winget install Microsoft.VisualStudio.2022.BuildTools --force --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.Windows11SDK.22000"`

Open the _x64 Native Tools Command Prompt for VS 2022_

Generate required files for building:
`cmake -G "Visual Studio 17 2022" -A x64 -B .\build`

Build:
`cmake --build .\build --config Release`

Run:
`.\build\Release\Immolate.exe`

### Linux (Debian)
Install dependencies:

```
sudo apt-get install cmake ocl-icd-opencl-dev build-essential
```

_NOTE: Remember to install the OpenCL driver depending on your hardware._

Build:
```
cmake -B build
cmake --build build --config Release
```

Run:
```
./build/Immolate
```


## Rust Interface
A zero-dependency Rust crate and CLI (`immolate`) are available at the repository root, exposing both the OpenCL GPU/CPU kernel host (`immolate::opencl`) and a 1:1 native Rust port of the Balatro RNG engine, filters, and analyzers (`immolate::instance`, `immolate::search`, `immolate::analyzer`, `immolate::filters`).

```bash
# Build and run tests
cargo build --release
cargo test

# List OpenCL devices or available filters
cargo run --release -- --list_devices
cargo run --release -- --list_filters

# Run an OpenCL filter (same flags as the C CLI)
cargo run --release -- -f double_legendary -s 1 -n 1000000 -g 256

# Run natively on CPU threads without OpenCL
cargo run --release -- --cpu -f erratic_flush_five -s 1 -n 100000 -c 10

# Analyze a seed natively in Rust
cargo run --release -- --analyze ALEEB --deck Ghost --stake Gold
cargo run --release -- --perkeo-analyze ALEEB
```

## Future Plans
- Full support with all features in Balatro 1.0.
- Support for AMD GPUs.
- Support for challenges.
- Saving output to a file.
- A GUI to interact with the searcher without having as much technical knowledge.
