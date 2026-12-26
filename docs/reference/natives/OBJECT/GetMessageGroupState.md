---
name: GetMessageGroupState
kind: native
category: OBJECT
status: stable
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

The message group's state, or 0 if the key is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetMessageGroupState(messageGroup))
```
