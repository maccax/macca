---
name: SetPedDesiredHeading
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedDesiredHeading

Sets the direction the ped should face.

```lua
SetPedDesiredHeading(ped: Ped, heading: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `heading` (number): Desired world heading in radians, wrapped over one full turn (2π).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedDesiredHeading(PlayerPedId(), 1.0)
```

See also: DoesEntityExist, IsEntityAPed
