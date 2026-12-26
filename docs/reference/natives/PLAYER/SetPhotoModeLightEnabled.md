---
name: SetPhotoModeLightEnabled
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# SetPhotoModeLightEnabled

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Turns a photo mode light on or off while preserving its slot and configured intensity.

```lua
SetPhotoModeLightEnabled(lightSlot: uint32, enabled: boolean): void
```

## Parameters

- `lightSlot` (uint32): Zero-based index in the allocated light array.
- `enabled` (boolean): True to enable, false to disable.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPhotoModeLightEnabled(lightSlot, enabled)
```
