---
name: SetPhotoModeLightRadius
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetPhotoModeLightRadius

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the apparent radius of a photo mode light and requests a geometry update.

```lua
SetPhotoModeLightRadius(lightIndex: uint32, radius: number): void
```

## Parameters

- `lightIndex` (uint32): Existing index below the current light count.
- `radius` (number): Likely radius, unit unknown.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPhotoModeLightRadius(lightIndex, radius)
```
