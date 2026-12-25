---
name: GetMessageGroupCount
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# GetMessageGroupCount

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
