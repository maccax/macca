---
name: GetWorldEventReferenceState
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetWorldEventReferenceState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the world event record state, or zero if missing.

```lua
GetWorldEventReferenceState(eventKey: bytes[16]): uint32
```

## Parameters

- `eventKey` (bytes[16]): Full world event reference.

## Returns

Reads the world event record state, or zero if missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- eventKey: full world event reference
print(GetWorldEventReferenceState(eventKey))
```
