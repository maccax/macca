---
name: GetMessageGroupCount
kind: native
category: OBJECT
status: stable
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

The group's message count, or 0 if the group is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetMessageGroupCount(messageGroup))
```
