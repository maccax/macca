---
name: IsNavmeshSwapActiveAtPosition
kind: native
category: PATH
status: experimental
confidence: verified
---

# IsNavmeshSwapActiveAtPosition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the navigation mesh swap is active in this cell. Height is ignored.

```lua
IsNavmeshSwapActiveAtPosition(swapId: int64, position: vector3): boolean
```

## Parameters

- `swapId` (int64): Navigation mesh swap ID.
- `position` (vector3): World position.

## Returns

Checks whether the navigation mesh swap is active in this cell. Height is ignored.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsNavmeshSwapActiveAtPosition(swapId, position)
```
