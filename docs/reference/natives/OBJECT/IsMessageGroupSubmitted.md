---
name: IsMessageGroupSubmitted
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# IsMessageGroupSubmitted

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the message group's ID submission was recorded. It does not guarantee all messages are available.

```lua
IsMessageGroupSubmitted(messageGroup: Hash): boolean
```

## Parameters

- `messageGroup` (Hash): Key of a group recognized by the message manager.

## Returns

Checks whether the message group's ID submission was recorded. It does not guarantee all messages are available.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsMessageGroupSubmitted(messageGroup)
```
