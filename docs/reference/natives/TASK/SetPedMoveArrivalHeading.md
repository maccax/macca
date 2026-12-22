---
name: SetPedMoveArrivalHeading
kind: native
category: TASK
status: stable
confidence: verified
---

# SetPedMoveArrivalHeading

Requests an arrival heading during the ped's current movement.

```lua
SetPedMoveArrivalHeading(ped: Ped, arrivalHeading: number): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `arrivalHeading` (number): Arrival heading in degrees, preferably between -180 and 180. The value 40000 keeps the unrestricted case.

## Returns

No return value.

## Notes

Client only. Checked in game on 22/12/2026: a ped who walked straight ahead turned towards the heading asked for on arrival. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
SetPedMoveArrivalHeading(PlayerPedId(), 90.0)
```
