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
- `attributeIndex` (uint32): What it does in a fight, by its number: [numbers.md](../../numbers.md) says what 92 of them do, for example 7 (always fights) or 8 (always runs away).
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- 7: this guard always fights, even against more than him
local function brave(guard)
    SetPedCombatAttributes(guard, 7, true)
end
```

See also: GetPedCombatAttribute
