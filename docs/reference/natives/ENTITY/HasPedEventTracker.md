---
name: HasPedEventTracker
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasPedEventTracker

Checks whether the character has an event tracker in the specified slot.

```lua
HasPedEventTracker(ped: Ped, trackerSlot: integer): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `trackerSlot` (integer): Event tracker slot on the character, from 0 to 3.

## Returns

True if the character has an event tracker in that slot.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasPedEventTracker(PlayerPedId(), 0))
```
