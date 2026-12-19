---
name: SetAttributeBaseRank
kind: native
category: ATTRIBUTE
status: stable
confidence: strong
---

# SetAttributeBaseRank

Sets the base rank of the selected ped attribute. GetAttributeRank also includes the modifier.

```lua
SetAttributeBaseRank(ped: Ped, attributeId: integer, baseRank: integer): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `attributeId` (integer): Attribute index from 0 to 36. The ped must have a record for the selected attribute. Examples: 1, 0, 3, 24.
- `baseRank` (integer): Base rank to assign. The upper limit depends on the attribute. A value of 100 occurs.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAttributeBaseRank(PlayerPedId(), 0, 0)
```

See also: GetAttributeRank
