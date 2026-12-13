---
name: SetPedGroupMemberPassengerIndex
kind: native
category: PED
status: experimental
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

Client only.

See also: DoesEntityExist, IsEntityAPed
