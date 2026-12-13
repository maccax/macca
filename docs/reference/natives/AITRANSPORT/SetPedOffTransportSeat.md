---
name: SetPedOffTransportSeat
kind: native
category: AITRANSPORT
status: experimental
confidence: probable
---

# SetPedOffTransportSeat

Removes the ped from its transport seat with the supplied detachment option.

```lua
SetPedOffTransportSeat(ped: Ped, detachMode: integer): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `detachMode` (integer): Seat removal option passed to the movement system. The domain is unconfirmed.

## Returns

No return value.

See also: IsPedExitingTransport, IsPedEnteringTransport, SetPedUseTransportSeatPreference, TaskExitTransport, GetPedInTransportSeat, TaskEnterTransport, ClearAllSeatPreferenceSlots, IsPedOnTransportEntity, IsTransportSeatOccupied
