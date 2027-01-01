# purevox

**purevox** is a lightweight, offline-first Windows CLI for cleaning voiceover WAV files. The reusable audio pipeline lives in a library crate, separate from the command-line interface.

## Features
- Local RNNoise noise reduction (480-sample frames)
- RMS-based silence trimming with configurable pause detection and padding
- Safe peak normalization
- 16/24/32-bit PCM and 32-bit float WAV input, downmixed to mono; 16-bit mono WAV output
- No network access at runtime; small Rust dependency set

## Build
Install the stable Rust toolchain, then run:

```powershell
cargo build --release
cargo test
```

## Usage

| Option | Default | Description |
|---|---:|---|
| `<input>` | — | Input WAV file |
| `<output>` | — | Output WAV file (parent folders are created) |
| `--no-denoise` | off | Disable RNNoise denoising |
| `--threshold-db <f32>` | `-38` | Silence threshold in dBFS |
| `--min-silence-ms <u32>` | `400` | Minimum gap duration eligible for removal |
| `--pad-ms <u32>` | `120` | Padding around detected speech |
| `--target-db <f32>` | `-1.5` | Normalized peak level (must be <= 0) |
| `--no-trim` | off | Disable silence trimming |
| `--no-normalize` | off | Disable peak normalization |
| `--overwrite` | off | Allow replacing an existing output file |

Examples:

```powershell
.\target\release\purevox.exe .\raw-voice.wav .\clean\voice.wav
.\target\release\purevox.exe .\raw-voice.wav .\clean\voice.wav --no-denoise --target-db -3 --overwrite
```

RNNoise is optimized for 48 kHz audio. Other sample rates are accepted with a warning; purevox does not resample them.

## Roadmap
- Additional audio containers and sample-rate conversion
- Batch processing and a GUI built on the public library API
- More detailed processing controls and optional audio previews

## License
MIT. This v0.1.0 repository includes an MIT license note; add a standard `LICENSE` file before redistributing if one is not already present.
