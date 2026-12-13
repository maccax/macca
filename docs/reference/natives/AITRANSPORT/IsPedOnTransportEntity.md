---
name: IsPedOnTransportEntity
kind: native
category: AITRANSPORT
status: experimental
confidence: strong
---

# IsPedOnTransportEntity

Checks whether the ped is currently on the specified transport.

```lua
IsPedOnTransportEntity(ped: Ped, transport: Entity): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `transport` (Entity): Live transport entity whose seats or configuration are being used.

## Returns

True when the ped is on the specified transport.

## Notes

Client only.

See also: IsPedExitingTransport, IsPedEnteringTransport, SetPedUseTransportSeatPreference, TaskExitTransport, GetPedInTransportSeat, SetPedOffTransportSeat, TaskEnterTransport, ClearAllSeatPreferenceSlots, IsTransportSeatOccupied
