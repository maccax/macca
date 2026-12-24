---
name: IsPedFacingPed
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedFacingPed

Checks whether the horizontal bearing to the other ped lies within the angular tolerance.

```lua
IsPedFacingPed(ped: Ped, targetPed: Ped, angle: number): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetPed` (Ped): Other ped involved in the operation.
- `angle` (number): Horizontal angular tolerance in degrees. 180 covers a half-turn. Observed values include 30, 45, 60, 90, 180.

## Returns

true if the horizontal bearing to the other ped lies within the angular tolerance, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- does 'ped' face the player, within 30 degrees?
local function facesMe(ped)
    return IsPedFacingPed(ped, PlayerPedId(), 30.0)
end
```

See also: DoesEntityExist, IsEntityAPed
