---
name: DoorSystemCheckActionFlag
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# DoorSystemCheckActionFlag

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests whether the selected door action flag is set.

```lua
DoorSystemCheckActionFlag(doorId: int64, actionIndex: integer): boolean
```

## Parameters

- `doorId` (int64): 64-bit identifier for a door-system entry. Preserve the identifier returned by the door lookup.
- `actionIndex` (integer): Index into the door's action bits, taken from the low byte. The valid set depends on the door.

## Returns

True if the selected door action flag is set.

## Notes

Experimental client call.
