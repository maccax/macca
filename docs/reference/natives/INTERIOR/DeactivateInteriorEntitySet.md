---
name: DeactivateInteriorEntitySet
kind: native
category: INTERIOR
status: stable
confidence: verified
---

# DeactivateInteriorEntitySet

Takes a set of furniture, walls or things out of an interior, on the same frame.

```lua
DeactivateInteriorEntitySet(interior: integer, setHash: Hash, updateOption: boolean = true): void
```

## Parameters

- `interior` (integer): Number of the interior, from GetInteriorAtCoords.
- `setHash` (Hash): The set, by its name or its hash: [interior-sets.md](../../interior-sets.md) has the 5,127 of them.
- `updateOption` (boolean): Role unknown: leave true.

## Returns

No return value.

## Notes

Client only. Tried in the game on 24/12/2026 on 71 sets of 7 interiors: nothing is left of the one that goes.

## Example

```lua
-- the flat with its furniture becomes a flat being painted: go there first, the game loads it when the player comes near
local interior = GetInteriorAtCoords(vector3(-1114.2, -1669.4, 4.4))
if interior ~= 0 and IsInteriorReady(interior) then
    DeactivateInteriorEntitySet(interior, 0xA87A0C72) -- what it has when the game starts
    ActivateInteriorEntitySet(interior, 0xA5C5366C) -- dust sheets and pots of paint
end
```

See also: ActivateInteriorEntitySet, IsInteriorEntitySetValid, IsInteriorEntitySetActive, GetInteriorAtCoords, IsInteriorReady
