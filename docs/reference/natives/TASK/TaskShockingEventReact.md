---
name: TaskShockingEventReact
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskShockingEventReact

Assigns the ped a reaction task for a shocking-event instance.

```lua
TaskShockingEventReact(ped: Ped, eventId: integer): void
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `eventId` (integer): Instance identifier returned when the shocking event is created.

## Returns

No return value.

## Notes

Client only. The observed operation uses a ped and an event instance. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- event: the number AddShockingEventForEntity gave.
TaskShockingEventReact(PlayerPedId(), event)
```
