---
name: SetPedGroupMemberPassengerIndex
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedGroupMemberPassengerIndex

Selects the group member's passenger seat index.

```lua
SetPedGroupMemberPassengerIndex(ped: Ped, seatIndex: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `seatIndex` (integer): Passenger-seat index to associate with the member. Its slot mapping is unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedGroupMemberPassengerIndex(PlayerPedId(), 0)
```

See also: DoesEntityExist, IsEntityAPed
