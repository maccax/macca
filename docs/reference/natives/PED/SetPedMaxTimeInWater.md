---
name: SetPedMaxTimeInWater
kind: native
category: PED
status: stable
confidence: probable
---

# SetPedMaxTimeInWater

Sets the maximum time the ped can spend in water.

```lua
SetPedMaxTimeInWater(ped: Ped, timeLimit: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `timeLimit` (number): Time limit. Its unit and upper bound remain unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedMaxTimeInWater(PlayerPedId(), 1.0)
```

See also: DoesEntityExist, IsEntityAPed
