---
name: ActivateInteriorEntitySet
kind: native
category: INTERIOR
status: stable
confidence: verified
---

# ActivateInteriorEntitySet

Puts a set of furniture, walls or things in an interior: the same flat can be lived in, empty, being painted, or full of boxes. It is there on the same frame.

```lua
ActivateInteriorEntitySet(interior: integer, setHash: Hash, variant: integer = 0, updateOption: boolean = true): void
```

## Parameters

- `interior` (integer): Number of the interior, from GetInteriorAtCoords.
- `setHash` (Hash): The set, by its name or its hash: [interior-sets.md](../../interior-sets.md) has the 5,127 of them.
- `variant` (integer): Role unknown: leave 0.
- `updateOption` (boolean): Role unknown: leave true.

## Returns

No return value.

## Notes

Client only. Tried in the game on 24/12/2026 on 71 sets of 7 interiors. A set does not take the place of another: take the old one away with DeactivateInteriorEntitySet. Some are the walls and the floor themselves: without them, the flat stands in the void. IsInteriorEntitySetActive answers true for an unknown name: only IsInteriorEntitySetValid says that it does not exist. For the player of this PC only: send an event to the others.

## Example

```lua
-- the flat with its furniture becomes a flat being painted: go there first, the game loads it when the player comes near
local interior = GetInteriorAtCoords(vector3(-1114.2, -1669.4, 4.4))
if interior ~= 0 and IsInteriorReady(interior) then
    DeactivateInteriorEntitySet(interior, 0xA87A0C72) -- what it has when the game starts
    ActivateInteriorEntitySet(interior, 0xA5C5366C) -- dust sheets and pots of paint
end
```

See also: DeactivateInteriorEntitySet, IsInteriorEntitySetValid, IsInteriorEntitySetActive, GetInteriorAtCoords, IsInteriorReady
