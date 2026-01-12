# niri-autofullscreen

Automatically full-width the first non-floating window in a Niri workspace

## Usage

1. Build binary with cargo build --release
```bash
 cargo build --release
```

2. Configure niri/config.kdl with spawn-sh-at-startup
```kdl
spawn-sh-at-startup "<path of binary>"
```

3. Verify binary execution
```bash
./target/release/niri-autofullscreen
```

## How It Works
- Monitors Niri workspace
- Detects first non-floating window
- Automatically activates and full-width mode

## Configuration Notes
- The config.kdl file is typically located in the niri configuration directory
- Ensure the binary path matches your actual build location
- You may need to grant execute permissions: `chmod +x target/release/niri-autofullscreen`