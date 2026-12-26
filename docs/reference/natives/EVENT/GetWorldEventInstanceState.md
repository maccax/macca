---
name: GetWorldEventInstanceState
kind: native
category: EVENT
status: experimental
confidence: verified
---

# GetWorldEventInstanceState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a world event instance into three outputs, one word and two flags. Failure clears all three outputs.

```lua
GetWorldEventInstanceState(eventId: bytes[16]): (boolean, integer, boolean, boolean)
```

## Parameters

- `eventId` (bytes[16]): Identifier of the event instance.

## Returns

- `result` (boolean): Not described yet.
- `state` (integer): Not described yet.
- `firstFlag` (boolean): Not described yet.
- `secondFlag` (boolean): Not described yet.

## Notes

Experimental client call.
