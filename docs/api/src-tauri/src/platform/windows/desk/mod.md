# src-tauri/src/platform/windows/desk/mod.rs

Eyes and a hand for one open window of Windows. The eyes are UI Automation, the same that screen readers use.

## open

```rust
pub fn open(target: TargetId, platform: &Arc<Platform>) -> Result<(Box<dyn WindowPort>, Box<dyn HandPort>), String>
```

Both for one window. An error when the window is gone, says nothing about itself, or belongs to TCursor.
