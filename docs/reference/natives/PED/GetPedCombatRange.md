---
name: GetPedCombatRange
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedCombatRange

Returns the ped's combat range setting.

```lua
GetPedCombatRange(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped's combat range setting.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedCombatRange(PlayerPedId()))
```

See also: SetPedCombatRange
