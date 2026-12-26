---
name: SetPedLegIkMode
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedLegIkMode

Selects a leg inverse-kinematics mode.

```lua
SetPedLegIkMode(ped: Ped, ikMode: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `ikMode` (integer): Leg IK mode, 0 through 3 inclusive. Individual mode names are not known yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedLegIkMode(PlayerPedId(), 0)
```

See also: DoesEntityExist, IsEntityAPed
