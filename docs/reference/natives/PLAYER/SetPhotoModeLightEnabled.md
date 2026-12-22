---
name: SetPhotoModeLightEnabled
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# SetPhotoModeLightEnabled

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
