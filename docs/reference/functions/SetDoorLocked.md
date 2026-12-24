---
name: SetDoorLocked
kind: function
category: OBJECT
status: stable
confidence: verified
---

# SetDoorLocked

Locks a door of the map, or frees it: a police station, a bank, a house for sale. Neither a player, nor a ped, nor a vehicle goes through.

```lua
SetDoorLocked(door: Hash, locked: boolean?, alone: boolean = false): void
```

## Parameters

- `door` (Hash): The door: [doors.md](../doors.md) has the 3,570 of the map, and GetDoors those around a place.
- `locked` (boolean?): true: closed and locked. false: free, even if the game locks it by itself. nil: it goes back to the game, as it was.
- `alone` (boolean): true: only this leaf. Without it, the other leaf of the same entrance follows.

## Notes

Client and server. On the server, for every player, those who join later too. On a client, for this player only, in front of what the server says. Each game sets only the doors within 120 metres of its player, and gives the others back. A resource that stops gives its doors back. The state is also readable as GetStateBagValue('doors', '0001776e'). 383 of the 3,570 doors have no known place yet: this function says so instead of locking them.

## Example

```lua
-- server: the vault opens for five minutes
SetDoorLocked(0x0001776E, true)
RegisterCommand('vault', function()
    SetDoorLocked(0x0001776E, false)
    Wait(300000)
    SetDoorLocked(0x0001776E, true)
end, true)
```

See also: GetDoors, IsDoorLocked, SetDoorOpen
