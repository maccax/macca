---
name: HasPedEventTracker
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# HasPedEventTracker

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the character has an event tracker in the specified slot.

```lua
HasPedEventTracker(ped: Ped, trackerSlot: integer): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `trackerSlot` (integer): Event tracker slot on the character, from 0 to 3.

## Returns

Checks whether the character has an event tracker in the specified slot.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
HasPedEventTracker(ped, trackerSlot)
```
