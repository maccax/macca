---
name: SubmitMessageGroupIds
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# SubmitMessageGroupIds

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a nonempty list of IDs to a message group. Leading entries receive separate handling.

```lua
SubmitMessageGroupIds(messageGroup: Hash, messageThreshold: uint32, messageIds: bytes[40]): void
```

## Parameters

- `messageGroup` (Hash): Key of a group recognized by the message manager.
- `messageThreshold` (uint32): Number of leading entries marked separately, from zero through the list size.
- `messageIds` (bytes[40]): 40-byte managed list header followed by contiguous sixteen-byte identifiers. The count is read at offset 8.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SubmitMessageGroupIds(messageGroup, messageThreshold, messageIds)
```
