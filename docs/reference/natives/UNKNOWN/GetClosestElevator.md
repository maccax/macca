---
name: GetClosestElevator
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# GetClosestElevator

Finds the elevator with the nearest floor point to the specified position. Returns zero on failure.

```lua
GetClosestElevator(position: vector3): Hash
```

## Parameters

- `position` (vector3): World position along the three axes.

## Returns

The key of the elevator with the nearest floor point, or 0 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetClosestElevator(GetEntityCoords(PlayerPedId())))
```
