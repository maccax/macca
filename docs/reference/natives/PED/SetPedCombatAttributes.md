---
name: SetPedCombatAttributes
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedCombatAttributes

Enables or disables one combat behaviour for the ped.

```lua
SetPedCombatAttributes(ped: Ped, attributeIndex: uint32, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `attributeIndex` (uint32): Combat attribute number, 0 through 162.
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetPedCombatAttributes(PlayerPedId(), 7, true)
```

See also: GetPedCombatAttribute
