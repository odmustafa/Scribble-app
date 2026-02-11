# Quick Start Guide

Get StepRecorder running in 5 minutes!

## Prerequisites

Make sure you have installed:
- ✅ [Node.js](https://nodejs.org/) v18+
- ✅ [Rust](https://www.rust-lang.org/tools/install)
- ✅ Platform-specific build tools (see below)

### macOS
```bash
xcode-select --install
```

### Windows
Install [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/downloads/)

## Installation Steps

### 1. Install Dependencies

```bash
npm install
```

This will install all frontend dependencies. Rust dependencies are handled automatically.

### 2. Run Development Mode

```bash
npm run tauri dev
```

The app will launch and open automatically. This may take a few minutes the first time as Rust compiles.

### 3. Grant Permissions (macOS only)

When prompted, grant the following permissions:
- Accessibility
- Screen Recording  
- Input Monitoring

Go to **System Preferences → Security & Privacy → Privacy** and enable each.

### 4. Test Recording

1. Click **"Start Recording"**
2. Enter a guide title (e.g., "Test Guide")
3. Perform a few actions:
   - Click some buttons
   - Type in a text field
   - Switch between windows
4. Click **"Stop Recording"**
5. View your guide with screenshots!

## Browser Extension (Optional)

To track browser interactions:

1. Navigate to `chrome://extensions/`
2. Enable **Developer mode**
3. Click **"Load unpacked"**
4. Select the `browser-extension` folder
5. Click the extension icon to start/stop recording

## Building for Production

```bash
npm run tauri build
```

Find your installer in:
- **macOS**: `src-tauri/target/release/bundle/dmg/`
- **Windows**: `src-tauri/target/release/bundle/msi/`

## Troubleshooting

### "command not found: npm"
Install [Node.js](https://nodejs.org/)

### "rustc not found"
Install [Rust](https://www.rust-lang.org/tools/install)

### macOS: "Cannot be opened"
```bash
xattr -cr /path/to/StepRecorder.app
```

### Windows: Antivirus Warning
Add an exception for StepRecorder - it uses system hooks for recording.

### Still Having Issues?
Check the full [README.md](README.md) or open an issue on GitHub.

## Next Steps

- 📖 Read the full [README](README.md)
- 🎨 Customize icons in `src-tauri/icons/`
- 🔧 Modify UI in `src/components/`
- 🦀 Extend Rust backend in `src-tauri/src/`

Happy recording! 🎉
