---
name: RegisterHatedTargetsAroundPed
kind: native
category: PED
status: stable
confidence: strong
---

# RegisterHatedTargetsAroundPed

Registers hostile targets near the ped.

```lua
RegisterHatedTargetsAroundPed(ped: Ped, radius: number, targetOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `radius` (number): Radius measured from the supplied centre, in world distance units.
- `targetOption` (boolean): Additional target switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterHatedTargetsAroundPed(PlayerPedId(), 1.0, true)
```

See also: DoesEntityExist, IsEntityAPed
