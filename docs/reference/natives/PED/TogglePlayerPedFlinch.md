---
name: TogglePlayerPedFlinch
kind: native
category: PED
status: experimental
confidence: probable
---

# TogglePlayerPedFlinch

Requests a flinch response relative to a position and distance.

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

Experimental.

See also: DoesEntityExist, IsEntityAPed
