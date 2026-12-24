---
name: GetPedCombatAttribute
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedCombatAttribute

Checks whether the ped has this combat attribute enabled.

```lua
GetPedCombatAttribute(ped: Ped, attributeIndex: uint32): boolean
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `attributeIndex` (uint32): Combat attribute number, 0 through 162.

## Returns

true if the ped has this combat attribute enabled, otherwise false.

## Notes

Client only. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
local ped = PlayerPedId()
print(GetPedCombatAttribute(ped, 7))
```

See also: SetPedCombatAttributes
