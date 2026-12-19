---
name: PedWasKilledByHeadshot
kind: native
category: PED
status: stable
confidence: strong
---

# PedWasKilledByHeadshot

Checks whether a headshot killed the ped.

```lua
PedWasKilledByHeadshot(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if a headshot killed the ped, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(PedWasKilledByHeadshot(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
