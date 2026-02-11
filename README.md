# StepRecorder

A cross-platform desktop application for creating step-by-step instruction guides by automatically recording your actions on both desktop applications and browser interactions.

## Features

- **Desktop Action Capture**: Tracks clicks, typing, and navigation across all desktop applications
- **Browser Integration**: Companion Chrome extension for tracking web interactions with DOM-level detail
- **Automatic Screenshot Capture**: Takes and annotates screenshots at each step
- **Smart Step Detection**: Filters noise and consolidates related actions
- **HTML & PDF Export**: Generate beautiful, responsive instruction guides
- **Cross-Platform**: Works on Windows and macOS

## Architecture

Built with:
- **Tauri 2.0** - Lightweight cross-platform framework
- **Rust** - High-performance backend for system-level capture
- **React** - Modern, responsive frontend UI
- **SQLite** - Local database for guide storage
- **Manifest V3 Extension** - Browser companion for web tracking

## Prerequisites

### All Platforms
- [Node.js](https://nodejs.org/) (v18 or higher)
- [Rust](https://www.rust-lang.org/tools/install) (latest stable)
- [pnpm](https://pnpm.io/) or npm

### macOS Additional Requirements
- Xcode Command Line Tools: `xcode-select --install`
- macOS 10.13 or higher

### Windows Additional Requirements
- [Microsoft Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/downloads/)
- Windows 10 version 1809 or higher

## Installation

### 1. Clone the Repository

```bash
git clone <repository-url>
cd step-recorder-app
```

### 2. Install Dependencies

```bash
# Install frontend dependencies
npm install

# Rust dependencies will be installed automatically during build
```

### 3. Build the Application

```bash
# Development build
npm run tauri dev

# Production build
npm run tauri build
```

The production build will create installers in `src-tauri/target/release/bundle/`.

## Platform-Specific Setup

### macOS Permissions

The application requires three system permissions:

1. **Accessibility**
   - Needed to detect UI elements being clicked
   - The app will prompt you to grant this permission
   - Go to: System Preferences → Security & Privacy → Privacy → Accessibility
   - Add StepRecorder to the list

2. **Screen Recording**
   - Needed to capture screenshots of other applications
   - Go to: System Preferences → Security & Privacy → Privacy → Screen Recording
   - Add StepRecorder to the list

3. **Input Monitoring**
   - Needed to capture keyboard and mouse events
   - Go to: System Preferences → Security & Privacy → Privacy → Input Monitoring
   - Add StepRecorder to the list

### Windows Setup

- **No special permissions required** for basic functionality
- Low-level hooks work with standard user privileges
- For code signing, you'll need a code signing certificate

## Browser Extension Setup

### Install the Extension

1. Build the extension:
   ```bash
   cd browser-extension
   # No build step needed - it's vanilla JavaScript
   ```

2. Load in Chrome:
   - Open `chrome://extensions/`
   - Enable "Developer mode"
   - Click "Load unpacked"
   - Select the `browser-extension` directory

3. The extension icon should appear in your toolbar

### Using the Extension

- Click the extension icon to see recording status
- Start/stop recording from either the desktop app or the extension
- The extension will automatically track:
  - Clicks on buttons, links, and form elements
  - Text input and form submissions
  - Page navigation
  - Screenshots of browser window at each step

## Usage

### Recording a Guide

1. **Launch StepRecorder**

2. **Start Recording**
   - Click "Start Recording" button
   - Enter a title for your guide
   - The app is now tracking all your actions

3. **Perform Your Task**
   - Click buttons, type text, navigate windows
   - Each meaningful action is automatically captured
   - Screenshots are taken at each step

4. **Stop Recording**
   - Click "Stop Recording" when done
   - Your guide is automatically saved

### Viewing & Editing Guides

1. **View Guides List**
   - All your guides appear on the main screen
   - See title, creation date, and step count

2. **Open a Guide**
   - Click "View" to see all steps
   - Each step shows:
     - Step number
     - Description of the action
     - Screenshot with annotation
     - Metadata (app name, window title, etc.)

### Exporting Guides

1. **Export as HTML**
   - Click "Export HTML" button
   - Choose save location
   - Generates a responsive, standalone HTML file
   - Screenshots are embedded as base64

2. **Export as PDF**
   - Click "Export PDF" button
   - Choose save location
   - Currently generates HTML file
   - Print to PDF from your browser (Ctrl/Cmd + P)

## Project Structure

```
step-recorder-app/
├── src/                    # React frontend
│   ├── components/         # React components
│   │   ├── RecordingControls.jsx
│   │   ├── GuideList.jsx
│   │   └── GuideViewer.jsx
│   ├── App.jsx            # Main App component
│   └── main.jsx           # Entry point
├── src-tauri/             # Rust backend
│   ├── src/
│   │   ├── main.rs        # Tauri app entry
│   │   ├── capture/       # OS-specific capture
│   │   │   ├── mod.rs
│   │   │   ├── windows.rs
│   │   │   └── macos.rs
│   │   ├── storage.rs     # SQLite database
│   │   ├── screenshot.rs  # Screenshot processing
│   │   └── guide.rs       # HTML/PDF generation
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
└── browser-extension/     # Chrome extension
    ├── manifest.json      # Extension manifest
    ├── src/
    │   ├── content.js     # Page interaction tracking
    │   ├── background.js  # Service worker
    │   └── popup.js       # Extension popup
    └── popup.html         # Popup UI
```

## Development

### Running in Development Mode

```bash
# Start frontend dev server and Tauri app
npm run tauri dev
```

The app will hot-reload when you make changes to frontend code. Rust changes require a restart.

### Building for Production

```bash
# Create production build
npm run tauri build
```

Outputs:
- **macOS**: `.dmg` and `.app` in `src-tauri/target/release/bundle/`
- **Windows**: `.msi` and `.exe` in `src-tauri/target/release/bundle/`

### Code Signing

#### macOS
1. Join the [Apple Developer Program](https://developer.apple.com/programs/) ($99/year)
2. Create a Developer ID Application certificate
3. Configure in `tauri.conf.json`:
   ```json
   {
     "tauri": {
       "bundle": {
         "macOS": {
           "signingIdentity": "Developer ID Application: Your Name (TEAM_ID)"
         }
       }
     }
   }
   ```

#### Windows
1. Obtain a code signing certificate (OV or EV)
2. Set environment variables:
   ```
   TAURI_SIGN_CERTIFICATE_THUMBPRINT=<thumbprint>
   ```

## Technical Details

### Capture Engine

**Windows**:
- Uses `SetWindowsHookEx` for global mouse/keyboard hooks
- UI Automation API for element detection
- No elevation required

**macOS**:
- Uses `CGEventTap` for global event monitoring
- Accessibility API (`AXUIElement`) for element inspection
- Requires accessibility permissions

### Screenshot Processing

- Captured as PNG for quality
- Converted to WebP lossless for 26% size reduction
- Programmatically annotated with step markers
- Stored in filesystem, indexed in SQLite

### Browser Extension

- Manifest V3 for modern Chrome/Firefox/Edge
- Content scripts for DOM interaction tracking
- Multiple selector strategies (ID > data-testid > aria-label > CSS)
- `captureVisibleTab()` for browser screenshots
- Native messaging for desktop app communication (TODO)

## Troubleshooting

### macOS: "StepRecorder" cannot be opened

- Right-click the app → Open
- Or: `xattr -cr /Applications/StepRecorder.app`

### Windows: Antivirus Blocking

- Some antivirus software may flag the app due to global hooks
- Add an exception for StepRecorder

### Extension Not Loading

- Ensure manifest.json is in the extension root
- Check Chrome DevTools console for errors
- Verify all file paths in manifest.json are correct

### Screenshots Not Capturing

- **macOS**: Grant Screen Recording permission
- **Windows**: Check if UAC is blocking capture
- Verify you're not trying to capture elevated applications

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Submit a pull request

## License

MIT License - see LICENSE file for details

## Acknowledgments

Built with guidance from:
- [Tauri Documentation](https://tauri.app/)
- [Mac Steps Recorder](https://github.com/Kinfolk7/mac-steps-recorder)
- [rrweb](https://github.com/rrweb-io/rrweb)
- [xcap](https://github.com/nashaofu/xcap)

## Support

For issues and questions:
- Create an issue on GitHub
- Check existing issues for solutions
- Review the troubleshooting section above
