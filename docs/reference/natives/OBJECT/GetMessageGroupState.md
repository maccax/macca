---
name: GetMessageGroupState
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# GetMessageGroupState

Reads the message group state. A missing key returns zero.

```lua
GetMessageGroupState(messageGroup: Hash): uint32
```

## Parameters

- `messageGroup` (Hash): Message group hash.

## Returns

Reads the message group state. A missing key returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- messageGroup: message group hash
print(GetMessageGroupState(messageGroup))
```
