---
name: TaskEnterTransport
kind: native
category: AITRANSPORT
status: experimental
confidence: guess
---

# TaskEnterTransport

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Issues an enter-transport instruction from a prepared movement request.

```lua
TaskEnterTransport(entryRequest: transport request input): void
```

## Parameters

- `entryRequest` (transport request input): Prepared transport task description with the ped and transport references. Its complete layout is not confirmed yet.

## Returns

No return value.

## Notes

A compatible binding for the game object or writable output is required.

See also: IsPedExitingTransport, IsPedEnteringTransport, SetPedUseTransportSeatPreference, TaskExitTransport, GetPedInTransportSeat, SetPedOffTransportSeat, ClearAllSeatPreferenceSlots, IsPedOnTransportEntity, IsTransportSeatOccupied
