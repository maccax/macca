---
name: TryGetWorldEventInstanceByReference
kind: native
category: EVENT
status: experimental
confidence: verified
---

# TryGetWorldEventInstanceByReference

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a world event instance handle by reference. A failed lookup leaves the output unchanged.

```lua
TryGetWorldEventInstanceByReference(eventRef: bytes[16]): (boolean, uint32)
```

## Parameters

- `eventRef` (bytes[16]): Full event reference, to be passed unchanged.

## Returns

- `result` (boolean): Looks up a world event instance handle by reference. A failed lookup leaves the output unchanged.
- `resolvedWorldHandle` (uint32): Full instance handle, written only if the lookup succeeds.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetWorldEventInstanceByReference(eventRef)
```
