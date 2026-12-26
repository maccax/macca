---
name: DoorSystemClearForcedOpenPlayer
kind: native
category: OBJECT
status: stable
confidence: strong
---

# DoorSystemClearForcedOpenPlayer

Clears the door's player-forced-open state.

```lua
DoorSystemClearForcedOpenPlayer(doorId: int64): void
```

## Parameters

- `doorId` (int64): 64-bit identifier for a door-system entry. Preserve the identifier returned by the door lookup.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Take the number from GetDoorIdFromHash: another one keeps one of the 1,250 places of the game until the game closes, and counts among the 500 doors that scripts can ask for.

## Example

```lua
-- doorHash: the key of a door of the game.
local door = GetDoorIdFromHash(doorHash)
DoorSystemClearForcedOpenPlayer(door)
```
