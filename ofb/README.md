# ofb

Rust CLI + GUI helper for [OpenFreebuds](https://github.com/melianmiko/OpenFreebuds) local HTTP RPC.

## Usage

```bash
ofb battery
ofb anc cancellation
ofb eq hi_fi_live
ofb quality connectivity
ofb latency toggle
ofb dual
ofb watch 1
ofb gui
ofb next_mode
ofb completions zsh | tee ~/.local/share/zsh/site-functions/_ofb
```

Env: `OFB_RPC` (default `http://127.0.0.1:19823`).

## Build / install

```bash
cargo install --path . --root ~/.local
ofb install-completions zsh
```

