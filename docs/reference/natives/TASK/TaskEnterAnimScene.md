---
name: TaskEnterAnimScene
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskEnterAnimScene

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Asks the ped to enter an animation scene and returns an opaque scene-task value.

```lua
TaskEnterAnimScene(ped: Ped, sceneData: record reference): int64
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `sceneData` (record reference): Prepared data for this action, passed by reference. Its field layout is incomplete.

## Returns

An opaque 64-bit value, or 0 on failure.

## Notes

Client only. No Lua binding for this reference layout. Scene-task data is a managed record. A zero return indicates failure. The lifetime of a nonzero result is not confirmed yet.

## Example

```lua
-- TaskEnterAnimScene requires a typed binding for reference arguments.
```
