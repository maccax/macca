---
name: ClearAllSeatPreferenceSlots
kind: native
category: AITRANSPORT
status: experimental
confidence: strong
---

# ClearAllSeatPreferenceSlots

Clears all transport seat preferences registered for the ped.

```lua
ClearAllSeatPreferenceSlots(ped: Ped): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.

## Returns

No return value.

## Notes

Client only.

See also: IsPedExitingTransport, IsPedEnteringTransport, SetPedUseTransportSeatPreference, TaskExitTransport, GetPedInTransportSeat, SetPedOffTransportSeat, TaskEnterTransport, IsPedOnTransportEntity, IsTransportSeatOccupied
