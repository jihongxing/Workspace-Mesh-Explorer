# Windows Platform Packaging Guide

## Build Release Binary

1. Build the application in release mode:
```bash
cargo build --release
```

2. The executable will be located at:
```
target/release/workspace-mesh-explorer.exe
```

## Test the Release Build

1. Run the release executable:
```bash
./target/release/workspace-mesh-explorer.exe
```

2. Verify all functionality works:
   - Window opens correctly
   - Projects can be added
   - File tree displays
   - Files can be opened
   - File monitoring works

## Package for Distribution

### Simple ZIP Distribution

1. Create a distribution directory:
```bash
mkdir -p dist/workspace-mesh-explorer
```

2. Copy the executable:
```bash
cp target/release/workspace-mesh-explorer.exe dist/workspace-mesh-explorer/
```

3. Create a ZIP archive:
```bash
cd dist
zip -r workspace-mesh-explorer-v0.1.0-windows.zip workspace-mesh-explorer/
```

## Release Checklist

- [ ] Build in release mode with optimizations
- [ ] Test all core functionality
- [ ] Verify no debug logs in release build
- [ ] Check executable size is reasonable
- [ ] Test on Windows 10
- [ ] Test on Windows 11
- [ ] Create distribution package
- [ ] Write release notes
- [ ] Tag the release in git
- [ ] Upload to distribution platform
