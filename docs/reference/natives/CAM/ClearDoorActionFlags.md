---
name: ClearDoorActionFlags
kind: native
category: CAM
status: stable
confidence: strong
---

# ClearDoorActionFlags

Clears the first eight action flags on the physical door.

```lua
ClearDoorActionFlags(doorId: int64): void
```

## Parameters

- `doorId` (int64): Full 64-bit door ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own. Take the number from GetDoorIdFromHash: another one keeps one of the 1,250 places of the game until the game closes, and counts among the 500 doors that scripts can ask for.

## Example

```lua
-- doorHash: the key of a door of the game.
local door = GetDoorIdFromHash(doorHash)
ClearDoorActionFlags(door)
```
