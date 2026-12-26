---
name: TaskExitTransport
kind: native
category: AITRANSPORT
status: experimental
confidence: guess
---

# TaskExitTransport

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Issues an exit-transport instruction from a prepared movement request.

```lua
TaskExitTransport(exitRequest: transport request input): void
```

## Parameters

- `exitRequest` (transport request input): Prepared transport task description with the ped and transport references. Its complete layout is not confirmed yet.

## Returns

No return value.

## Notes

A compatible binding for the game object or writable output is required.

See also: IsPedExitingTransport, IsPedEnteringTransport, SetPedUseTransportSeatPreference, GetPedInTransportSeat, SetPedOffTransportSeat, TaskEnterTransport, ClearAllSeatPreferenceSlots, IsPedOnTransportEntity, IsTransportSeatOccupied
