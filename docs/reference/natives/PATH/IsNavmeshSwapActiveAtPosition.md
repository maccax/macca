---
name: IsNavmeshSwapActiveAtPosition
kind: native
category: PATH
status: stable
confidence: verified
---

# IsNavmeshSwapActiveAtPosition

Checks whether the navigation mesh swap is active in this cell. Height is ignored.

```lua
IsNavmeshSwapActiveAtPosition(swapId: int64, position: vector3): boolean
```

## Parameters

- `swapId` (int64): Navigation mesh swap ID.
- `position` (vector3): World position.

## Returns

True if the navigation mesh swap is active in the cell regardless of height.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsNavmeshSwapActiveAtPosition(0, GetEntityCoords(PlayerPedId())))
```
