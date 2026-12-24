---
name: SetPedMaxTimeInWater
kind: native
category: PED
status: stable
confidence: probable
---

# SetPedMaxTimeInWater

Sets the base time in water in seconds. A negative value restores the ped's default. A higher-priority limit can override it.

```lua
SetPedMaxTimeInWater(ped: Ped, timeLimitSeconds: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `timeLimitSeconds` (number): The limit, in seconds.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a minute under water
SetPedMaxTimeInWater(PlayerPedId(), 60.0)
```

See also: DoesEntityExist, IsEntityAPed
