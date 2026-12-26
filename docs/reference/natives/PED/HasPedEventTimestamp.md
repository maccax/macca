---
name: HasPedEventTimestamp
kind: native
category: PED
status: experimental
confidence: strong
---

# HasPedEventTimestamp

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether an event has a recorded timestamp on the ped.

```lua
HasPedEventTimestamp(ped: Ped, eventId: uint32): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.
- `eventId` (uint32): Event index from 0 to 291, including observed value 162.

## Returns

Checks whether an event has a recorded timestamp on the ped.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- eventId: event index from 0 to 291, including observed value 162
print(HasPedEventTimestamp(PlayerPedId(), eventId))
```
