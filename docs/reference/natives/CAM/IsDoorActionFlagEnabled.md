---
name: IsDoorActionFlagEnabled
kind: native
category: CAM
status: stable
confidence: strong
---

# IsDoorActionFlagEnabled

Tests a door action using a single flag mask.

```lua
IsDoorActionFlagEnabled(doorId: int64, actionFlag: int64): boolean
```

## Parameters

- `doorId` (int64): Full 64-bit door ID.
- `actionFlag` (int64): 64-bit mask for one action.

## Returns

True if the specified flag enables the door action.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- doorHash: the key of a door of the game.
local door = GetDoorIdFromHash(doorHash)
print(IsDoorActionFlagEnabled(door, 0))
```
