---
name: RequestMessageGroupRefresh
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# RequestMessageGroupRefresh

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
