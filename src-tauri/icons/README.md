# Application Icons

Place your application icons here:

- `32x32.png` - 32x32 pixels
- `128x128.png` - 128x128 pixels
- `128x128@2x.png` - 256x256 pixels (retina)
- `icon.icns` - macOS icon bundle
- `icon.ico` - Windows icon

## Generating Icons

You can use Tauri's icon generator:

```bash
npm install --save-dev @tauri-apps/cli

# From a source image (e.g., icon.png at 1024x1024)
npm run tauri icon /path/to/icon.png
```

This will automatically generate all required icon sizes and formats.

Alternatively, use online tools:
- https://cthedot.de/icongen/ (for .icns)
- https://www.icoconverter.com/ (for .ico)
