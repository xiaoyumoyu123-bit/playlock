# Build the standalone PlayLock interactive lock-overlay executable.
$ErrorActionPreference = 'Stop'
$rustLld = 'C:\Users\pc\.rustup\toolchains\stable-x86_64-pc-windows-msvc\lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe'
rustc .\playlock.rs --edition 2021 -C opt-level=2 -C linker=$rustLld -o .\outputs\PlayLock.exe
