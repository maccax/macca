---
name: GetThreadWorldEventReference
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetThreadWorldEventReference

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the thread's world event reference, or an empty reference for a missing or finished thread.

```lua
GetThreadWorldEventReference(threadId: integer): bytes[16]
```

## Parameters

- `threadId` (integer): ID of the thread to query.

## Returns

Returns the thread's world event reference, or an empty reference for a missing or finished thread.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- threadId: iD of the thread to query
print(GetThreadWorldEventReference(threadId))
```
