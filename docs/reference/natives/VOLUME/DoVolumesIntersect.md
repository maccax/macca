---
name: DoVolumesIntersect
kind: native
category: VOLUME
status: stable
confidence: strong
---

# DoVolumesIntersect

Checks whether two volumes overlap, including their child shapes.

```lua
DoVolumesIntersect(firstVolume: integer, secondVolume: integer): boolean
```

## Parameters

- `firstVolume` (integer): First valid volume.
- `secondVolume` (integer): Second valid volume.

## Returns

True if the volumes overlap, including their child shapes.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoVolumesIntersect(0, 0))
```
