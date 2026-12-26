---
name: DoorSystemSetDoorState
kind: native
category: OBJECT
status: stable
confidence: verified
---

# DoorSystemSetDoorState

Changes the settings of a door, the lock first.

```lua
DoorSystemSetDoorState(doorId: int64, primary: boolean, mask: integer, values: integer, option: integer): void
```

## Parameters

- `doorId` (int64): The door, as GetDoorIdFromHash gives it.
- `primary` (boolean): true or false: a door has two sets of settings, and each one is cleared on its own by DoorSystemClearDoorState.
- `mask` (integer): The settings to change, one bit each: 1 is the lock.
- `values` (integer): Their new values, on the same bits: 1 to lock, 0 to free.
- `option` (integer): 0 in the game.

## Notes

Client only. Seen in game on 24/12/2026. The settings 0, 20 and 21 (the bits 1, 1048576 and 2097152) stop the player. 22 keeps the door wide open. Each door asked for keeps one of the places of the game: SetDoorLocked does it all for you, for every player, and gives the place back.

## Example

```lua
-- client: locked, then shut
local door = GetDoorIdFromHash(0x0001776E)
DoorSystemSetDoorState(door, true, 1, 1, 0)
DoorSystemForceShut(door, false, 0)
```

See also: DoorSystemClearDoorState, SetDoorLocked
