# Manual Regression Test Checklist

## Pre-Test Setup
- [ ] Build the application in release mode: `cargo build --release`
- [ ] Prepare test project directories with various file types
- [ ] Clear any previous application state

---

## Test Suite 1: Project Management

### Add Project
- [ ] Click "Add Project" button
- [ ] Select a valid project directory
- [ ] Verify project appears in workspace panel
- [ ] Verify project name is displayed correctly
- [ ] Verify project status is "Active"

### Switch Project
- [ ] Add multiple projects
- [ ] Click on different projects in workspace panel
- [ ] Verify file tree updates to selected project
- [ ] Verify active indicator moves to selected project

---

## Test Suite 2: File Tree Navigation

### Expand/Collapse Directories
- [ ] Click the disclosure icon on a directory
- [ ] Verify directory expands and shows children
- [ ] Click the disclosure icon again on an expanded directory
- [ ] Verify directory collapses and hides children

### File Tree Sorting
- [ ] Verify directories appear before files
- [ ] Verify items are sorted alphabetically within their type

### Hidden Files
- [ ] Verify hidden files (starting with .) are not shown
- [ ] Verify .git directory is not shown

### Ignored Directories
- [ ] Verify node_modules is not shown
- [ ] Verify target directory is not shown
- [ ] Verify build/dist directories are not shown

---

## Test Suite 3: File Viewing

### Open File
- [ ] Double-click a text file in file tree
- [ ] Verify file opens in viewer panel
- [ ] Verify tab is created with file name
- [ ] Verify file content is displayed

### Open Multiple Files
- [ ] Open 3-5 different files
- [ ] Verify each opens in a new tab
- [ ] Verify tabs are displayed in tab bar

### Switch Between Tabs
- [ ] Click on different tabs
- [ ] Verify active tab is highlighted
- [ ] Verify content updates to selected tab

### Close Tab
- [ ] Click `x` button on a tab
- [ ] Verify tab closes
- [ ] Verify active tab updates to adjacent tab

### Line Numbers
- [ ] Toggle "Line Numbers" checkbox
- [ ] Verify line numbers appear/disappear
- [ ] Verify line numbers are correctly aligned

---

## Test Suite 4: File Monitoring

### Detect File Modification
- [ ] Open a file in the viewer
- [ ] Externally modify the file (using another editor)
- [ ] Wait 1-2 seconds
- [ ] Verify file status changes to `Modified`
- [ ] Verify reload button appears

### Reload Modified File
- [ ] Click reload button on modified file
- [ ] Verify file content updates
- [ ] Verify status changes back to `Clean`
- [ ] Verify reload button disappears

### Detect File Deletion
- [ ] Open a file in the viewer
- [ ] Externally delete the file
- [ ] Wait 1-2 seconds
- [ ] Verify file status changes to `Deleted`
- [ ] Verify file disappears from file tree

### Detect File Creation
- [ ] Create a new file in project directory
- [ ] Wait 1-2 seconds
- [ ] Verify new file appears in file tree

### Detect File Rename
- [ ] Rename a file externally
- [ ] Wait 1-2 seconds
- [ ] Verify old file name disappears from tree
- [ ] Verify new file name appears in tree

---

## Test Suite 5: Safe Preview Fallbacks

### Binary-Like File Notice
- [ ] Open a binary-like file from the file tree
- [ ] Verify the viewer shows a notice page instead of raw broken text
- [ ] Verify `Hex View` is available
- [ ] Verify `Force Open` is available

### Hex Preview
- [ ] Open a binary-like file in hex preview
- [ ] Verify the viewer shows offset, hex bytes, and ASCII preview columns
- [ ] Verify large binary-like files show a truncated preview message when appropriate

### Force Text Fallback
- [ ] Force open a binary-like file as text
- [ ] Verify the viewer opens in text mode with a warning
- [ ] Verify content is sanitized rather than crashing the viewer

---

## Test Suite 6: UI States

### Empty Workspace
- [ ] Start application with no projects
- [ ] Verify workspace panel shows empty state
- [ ] Verify message: "No projects yet"

### No Project Selected
- [ ] Have projects in workspace but none selected
- [ ] Verify file tree shows empty state
- [ ] Verify message: "No project selected"

### No Files Open
- [ ] Select a project but don't open any files
- [ ] Verify viewer shows empty state
- [ ] Verify message: "No files open"

---

## Post-Test

### Issues Found
- [ ] Document any bugs or unexpected behavior
- [ ] Note performance issues

### Test Environment
- OS: _______________
- Build: Release / Debug
- Date: _______________
- Tester: _______________
