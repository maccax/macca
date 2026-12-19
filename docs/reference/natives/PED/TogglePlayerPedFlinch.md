---
name: TogglePlayerPedFlinch
kind: native
category: PED
status: stable
confidence: verified
---

# TogglePlayerPedFlinch

Requests a flinch relative to the point. The radius is subtracted from the distance, with a minimum of zero.

```lua
TogglePlayerPedFlinch(playerPed: Ped, position: vector3, radius: number): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().
- `position` (vector3): World coordinates of the point, in world distance units.
- `radius` (number): Distance deducted from the separation between the player ped and the supplied point.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TogglePlayerPedFlinch(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0)
```

See also: DoesEntityExist, IsEntityAPed
