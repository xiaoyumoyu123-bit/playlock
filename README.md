# PlayLock

PlayLock is a playful, full-screen desktop lock overlay. It is deliberately **not** a replacement for the Windows sign-in screen and does not alter, store, or bypass a Windows account password.

## Experience

- Start an interactive scene with a living, animated Aurora wallpaper.
- Select a custom PNG, JPG, BMP, or GIF image wallpaper from your computer. (GIF images currently display their first frame; the Aurora scene provides the animated wallpaper.)
- Wake the illustrated guardian by tapping its eyes in the rhythm **left → right → left**.
- Receive visual feedback, progress lights, and a reset hint when the rhythm is wrong.

Once the interactive overlay opens, completing the eye-tap rhythm returns to PlayLock's setup screen. Windows account security remains unchanged throughout.

## Files

- `playlock.rs` — native Windows UI and interaction source.
- `build.ps1` — reproducible build command.
- `outputs\PlayLock.exe` — standalone executable.

## Rebuild

```powershell
.\build.ps1
```

The application is compiled locally with the available Rust toolchain; no Python installation is needed to run the EXE.

