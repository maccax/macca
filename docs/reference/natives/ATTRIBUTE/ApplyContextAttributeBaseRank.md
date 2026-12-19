---
name: ApplyContextAttributeBaseRank
kind: native
category: ATTRIBUTE
status: stable
confidence: strong
---

# ApplyContextAttributeBaseRank

Applies the base rank from the current context to the selected ped attribute.

```lua
ApplyContextAttributeBaseRank(ped: Ped, attributeIndex: integer): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `attributeIndex` (integer): Attribute whose base rank is set. The complete index list is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ApplyContextAttributeBaseRank(PlayerPedId(), 0)
```
