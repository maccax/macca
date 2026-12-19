---
name: IsPedLookingAtCoord
kind: native
category: TASK
status: stable
confidence: verified
---

# IsPedLookingAtCoord

Checks whether the ped is looking towards a position.

```lua
IsPedLookingAtCoord(ped: Ped, position: vector3, tolerance: number): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `tolerance` (number): Tolerance used in the direction test. The angular scale is unconfirmed. Observed values include 0.1, 1.0.

## Returns

true if the ped is looking towards a position, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedLookingAtCoord(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0))
```
