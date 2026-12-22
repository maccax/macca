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
- `arrivalHeading` (number): Arrival heading in radians, preferably between -π and π. The value 40000 keeps the unrestricted case.

## Returns

No return value.

## Notes

Client only. Checked in game on 22/12/2026: a ped who walked straight ahead turned towards the heading asked for on arrival.

## Example

```lua
SetPedMoveArrivalHeading(PlayerPedId(), 1.0)
```
