---
name: RequestMessageGroupRefresh
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# RequestMessageGroupRefresh

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a group refresh if its state and age allow it.

```lua
RequestMessageGroupRefresh(messageGroup: Hash): void
```

## Parameters

- `messageGroup` (Hash): Message group hash.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- messageGroup: message group hash
RequestMessageGroupRefresh(messageGroup)
```
