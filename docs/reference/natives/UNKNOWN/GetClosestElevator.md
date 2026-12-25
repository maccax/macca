---
name: GetClosestElevator
kind: native
category: UNKNOWN
status: experimental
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

Finds the elevator with the nearest floor point to the specified position. Returns zero on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetClosestElevator(GetEntityCoords(PlayerPedId())))
```
