---
name: IsPedEnteringTransport
kind: native
category: AITRANSPORT
status: experimental
confidence: strong
---

# IsPedEnteringTransport

Checks whether the ped is entering the specified transport, with an optional task-state check.

```lua
IsPedEnteringTransport(ped: Ped, transport: Entity, requireEntryTask: boolean): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `transport` (Entity): Live transport entity whose seats or configuration are being used.
- `requireEntryTask` (boolean): True requires one of the ped’s entry-task states to match before checking the target transport.

## Returns

True when the entry and target checks pass.

## Notes

Client only.

See also: IsPedExitingTransport, SetPedUseTransportSeatPreference, TaskExitTransport, GetPedInTransportSeat, SetPedOffTransportSeat, TaskEnterTransport, ClearAllSeatPreferenceSlots, IsPedOnTransportEntity, IsTransportSeatOccupied
