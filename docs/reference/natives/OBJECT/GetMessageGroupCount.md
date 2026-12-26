---
name: GetMessageGroupCount
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# GetMessageGroupCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the number of messages in the group, or zero if missing.

```lua
GetMessageGroupCount(messageGroup: Hash): uint32
```

## Parameters

- `messageGroup` (Hash): Message group hash.

## Returns

Returns the number of messages in the group, or zero if missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- messageGroup: message group hash
print(GetMessageGroupCount(messageGroup))
```
