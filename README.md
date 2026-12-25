# caps-toast

`caps-toast` shows a small, click-through notification when the Caps Lock LED changes. The toast stays visible for one second, then fades out over half a second.

## Run

You need Linux, a Wayland compositor with layer-shell support, and read access to your keyboard's `/dev/input/event*` device. The app watches the first accessible input device whose name contains `kb` (case-insensitive).

The included `setup.sh` grants your desktop user read access to the specific keyboard path named in the script. If necessary, update that path to match your device under `/dev/input/by-id/` before running `./setup.sh` as your desktop user. Only grant access to the intended device: read access also allows reading its keystrokes.

```sh
nix develop  # optional: provides Rust and the runtime libraries
cargo run --locked
```

## Development

- `src/main.rs` is the binary entry point; `src/lib.rs` exposes the app runner.
- `src/app.rs` wires the Iced UI and subscriptions together.
- `src/input.rs` reads keyboard events and translates Caps Lock LED changes.
- `src/toast.rs` manages the toast timing and opacity.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The unit tests don't need a Wayland session or keyboard access.
