---
name: IsPedExitingTransport
kind: native
category: AITRANSPORT
status: experimental
confidence: strong
---

# IsPedExitingTransport

Checks the ped’s exit task state after validating the ped and transport.

```lua
IsPedExitingTransport(ped: Ped, transport: Entity): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `transport` (Entity): Live transport entity whose seats or configuration are being used.

## Returns

True when the checked exit-task state is active.

## Notes

Client only.

See also: IsPedEnteringTransport, SetPedUseTransportSeatPreference, TaskExitTransport, GetPedInTransportSeat, SetPedOffTransportSeat, TaskEnterTransport, ClearAllSeatPreferenceSlots, IsPedOnTransportEntity, IsTransportSeatOccupied
