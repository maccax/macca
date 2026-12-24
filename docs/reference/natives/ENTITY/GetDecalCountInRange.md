---
name: GetDecalCountInRange
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetDecalCountInRange

Counts decals of the selected type that roughly overlap the sphere. Decal size extends the test range.

```lua
GetDecalCountInRange(decalType: Hash, position: vector3, radius: number): uint32
```

## Parameters

- `decalType` (Hash): Nonzero hash of the decal type to find.
- `position` (vector3): World position.
- `radius` (number): Positive area radius.

## Returns

Counts decals of the selected type that roughly overlap the sphere. Decal size extends the test range.

## Notes

Client only. Checked in game on 21/12/2026: 0, then 1 with a band painted by AddDecal, then 0 once removed.

## Example

```lua
local BAND = 0xE7E5BA92 -- a band of paint, see AddDecal
print(GetDecalCountInRange(BAND, GetEntityCoords(PlayerPedId()), 5.0))
```
