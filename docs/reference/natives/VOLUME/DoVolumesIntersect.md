---
name: DoVolumesIntersect
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# DoVolumesIntersect

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether two volumes overlap, including their child shapes.

```lua
DoVolumesIntersect(firstVolume: integer, secondVolume: integer): boolean
```

## Parameters

- `firstVolume` (integer): First valid volume.
- `secondVolume` (integer): Second valid volume.

## Returns

Checks whether two volumes overlap, including their child shapes.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- firstVolume: first valid volume
-- secondVolume: second valid volume
print(DoVolumesIntersect(firstVolume, secondVolume))
```
