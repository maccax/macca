---
name: PedClearLocoMotion
kind: native
category: PED
status: stable
confidence: strong
---

# PedClearLocoMotion

Clears the ped's locomotion override.

```lua
PedClearLocoMotion(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
PedClearLocoMotion(PlayerPedId())
```

See also: DoesEntityExist, IsEntityAPed
