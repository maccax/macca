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
- `heading` (number): Desired world heading in degrees, wrapped over one full turn (360).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
SetPedDesiredHeading(PlayerPedId(), 90.0)
```

See also: DoesEntityExist, IsEntityAPed
