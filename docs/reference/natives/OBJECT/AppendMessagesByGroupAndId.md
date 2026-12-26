---
name: AppendMessagesByGroupAndId
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# AppendMessagesByGroupAndId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Appends up to 32 matching group messages with their title, body and button to the list.

```lua
AppendMessagesByGroupAndId(messageGroup: Hash, messageGuid: bytes[16], messageList: int64): int64
```

## Parameters

- `messageGroup` (Hash): Key of a group recognized by the message manager.
- `messageGuid` (bytes[16]): Complete sixteen-byte message identifier passed by value.
- `messageList` (int64): Address of an existing managed list reference compatible with the results. New entries are appended.

## Returns

Appends up to 32 matching group messages with their title, body and button to the list.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AppendMessagesByGroupAndId(messageGroup, messageGuid, messageList)
```
