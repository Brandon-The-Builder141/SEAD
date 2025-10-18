# SEAD Icons

Place your icon files here. You need the following files:

- `32x32.png` - 32x32 pixel PNG
- `128x128.png` - 128x128 pixel PNG
- `128x128@2x.png` - 256x256 pixel PNG (for retina displays)
- `icon.icns` - macOS icon bundle
- `icon.ico` - Windows icon file
- `icon.png` - System tray icon

## Generating Icons

You can use tools like:
- https://www.icoconverter.com/
- https://iconverticons.com/online/
- Or use `cargo tauri icon` command with a source image

For now, the build process will use default Tauri icons if these are not present.

