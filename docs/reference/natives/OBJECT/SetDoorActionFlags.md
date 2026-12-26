---
name: SetDoorActionFlags
kind: native
category: OBJECT
status: stable
confidence: strong
---

# SetDoorActionFlags

Sends an option mask and a switch to a door. The effect of each option is not confirmed yet.

```lua
SetDoorActionFlags(doorId: int64, flags: int64, enabled: boolean): void
```

## Parameters

- `doorId` (int64): Door identifier.
- `flags` (int64): Mask of actions to change.
- `enabled` (boolean): Requested state for the selection, polarity not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Take the number from GetDoorIdFromHash: another one keeps one of the 1,250 places of the game until the game closes, and counts among the 500 doors that scripts can ask for.

## Example

```lua
-- doorHash: the key of a door of the game.
local door = GetDoorIdFromHash(doorHash)
SetDoorActionFlags(door, 0, true)
```
