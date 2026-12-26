---
name: IsMessageGroupSubmitted
kind: native
category: OBJECT
status: stable
confidence: strong
---

# IsMessageGroupSubmitted

Checks whether the message group's ID submission was recorded. It does not guarantee all messages are available.

```lua
IsMessageGroupSubmitted(messageGroup: Hash): boolean
```

## Parameters

- `messageGroup` (Hash): Key of a group recognized by the message manager.

## Returns

True if submission of the message group ID was recorded, even if some messages are unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsMessageGroupSubmitted(messageGroup))
```
