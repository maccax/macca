---
name: IsPedRespondingToEvent
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedRespondingToEvent

Tests whether the ped is responding to the event type.

```lua
IsPedRespondingToEvent(ped: Ped, eventOrdinal: integer): boolean
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `eventOrdinal` (integer): What it reacts to, by its number: [numbers.md](../../numbers.md) has the 271 of them.

## Returns

True if the ped is responding.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedRespondingToEvent(PlayerPedId(), 0))
```
