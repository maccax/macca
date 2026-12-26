---
name: DoorSystemClearDoorState
kind: native
category: OBJECT
status: stable
confidence: verified
---

# DoorSystemClearDoorState

Clears what a script has set on a door: it is free again.

```lua
DoorSystemClearDoorState(doorId: int64, primary: boolean): void
```

## Parameters

- `doorId` (int64): The door, as GetDoorIdFromHash gives it.
- `primary` (boolean): Which of the two sets of settings to clear, as given to DoorSystemSetDoorState.

## Notes

Client only. Seen in game on 24/12/2026. Each door asked for keeps one of the places of the game: SetDoorLocked does it all for you, for every player, and gives the place back.

## Example

```lua
-- client
DoorSystemClearDoorState(GetDoorIdFromHash(0x0001776E), true)
```

See also: DoorSystemSetDoorState, SetDoorLocked
