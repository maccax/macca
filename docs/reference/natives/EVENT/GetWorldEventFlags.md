---
name: GetWorldEventFlags
kind: native
category: EVENT
status: experimental
confidence: strong
---

# GetWorldEventFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the flags of a world event instance. A missing instance returns zero.

```lua
GetWorldEventFlags(eventId: bytes[16]): uint32
```

## Parameters

- `eventId` (bytes[16]): Full world event instance reference.

## Returns

Reads the flags of a world event instance. A missing instance returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- eventId: full world event instance reference
print(GetWorldEventFlags(eventId))
```
