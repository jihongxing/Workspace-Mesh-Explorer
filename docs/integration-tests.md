# Integration Tests

## Test: Add Project and Load File Tree

**Objective**: Verify that adding a project loads the file tree correctly.

**Steps**:
1. Create a test project directory with known structure
2. Add the project to workspace
3. Verify project appears in workspace list
4. Verify file tree is loaded
5. Verify file tree contains expected files and directories

**Expected Result**: File tree matches the actual directory structure.

---

## Test: Open File in Viewer

**Objective**: Verify that double-clicking a file opens it in the viewer.

**Steps**:
1. Add a project with test files
2. Navigate to a file in the file tree
3. Double-click the file
4. Verify tab is created in viewer
5. Verify file content is displayed correctly

**Expected Result**: File opens in a new tab with correct content.

---

## Test: File Modification Detection

**Objective**: Verify that external file modifications are detected and reflected in UI.

**Steps**:
1. Add a project and open a file
2. Externally modify the file content
3. Wait for file watcher to detect change
4. Verify file state changes to "Dirty"
5. Click reload button
6. Verify content is updated

**Expected Result**: File state updates to Dirty, reload button appears, content refreshes on reload.

---

## Test: File Deletion Detection

**Objective**: Verify that external file deletions are detected.

**Steps**:
1. Add a project and open a file
2. Externally delete the file
3. Wait for file watcher to detect deletion
4. Verify file state changes to "Deleted"
5. Verify file is removed from tree

**Expected Result**: File state shows as Deleted, file disappears from tree.

---

## Test: Project Switching

**Objective**: Verify that switching between projects works correctly.

**Steps**:
1. Add two projects
2. Open files from project A
3. Switch to project B
4. Verify file tree updates to project B
5. Switch back to project A
6. Verify tabs from project A are still open

**Expected Result**: File tree updates correctly, tabs persist across switches.

---

## Test: Multiple Tabs Management

**Objective**: Verify tab management (open, close, switch).

**Steps**:
1. Open multiple files
2. Verify each file opens in a new tab
3. Switch between tabs
4. Close individual tabs
5. Verify active tab updates correctly

**Expected Result**: Tabs open, switch, and close without errors.

---

## Test: Event Debouncing

**Objective**: Verify that rapid file changes are debounced.

**Steps**:
1. Add a project and open a file
2. Rapidly modify the file multiple times (within 300ms)
3. Verify only one event is processed after debounce period
4. Verify UI updates only once

**Expected Result**: Multiple rapid changes result in single UI update.

---

## Test: Ignored Directories

**Objective**: Verify that ignored directories (node_modules, target, .git) are not scanned.

**Steps**:
1. Create project with node_modules, target, .git directories
2. Add project to workspace
3. Verify file tree does not contain ignored directories

**Expected Result**: Ignored directories are not visible in file tree.

---

## Test: Deep Directory Scanning

**Objective**: Verify that deep directory structures respect max depth limit.

**Steps**:
1. Create project with deeply nested directories (>10 levels)
2. Add project to workspace
3. Verify scanning stops at max depth (10 levels)

**Expected Result**: Directories beyond depth 10 are not scanned.

---

## Test: Empty Project Handling

**Objective**: Verify that empty projects are handled gracefully.

**Steps**:
1. Create an empty directory
2. Add as project
3. Verify empty state UI is shown in file tree panel

**Expected Result**: Empty state message displayed, no errors.
