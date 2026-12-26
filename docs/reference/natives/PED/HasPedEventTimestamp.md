---
name: HasPedEventTimestamp
kind: native
category: PED
status: stable
confidence: strong
---

# HasPedEventTimestamp

Checks whether an event has a recorded timestamp on the ped.

```lua
HasPedEventTimestamp(ped: Ped, eventId: uint32): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.
- `eventId` (uint32): Event index from 0 to 291, including observed value 162.

## Returns

True if the ped has a timestamp for the event.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasPedEventTimestamp(PlayerPedId(), 0))
```
