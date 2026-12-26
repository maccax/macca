---
name: RequestMessageGroupRefresh
kind: native
category: OBJECT
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestMessageGroupRefresh(messageGroup)
```
