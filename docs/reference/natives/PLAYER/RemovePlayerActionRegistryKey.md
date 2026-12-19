---
name: RemovePlayerActionRegistryKey
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# RemovePlayerActionRegistryKey

Removes the matching 64-bit key from the player action registry and decreases the entry count. An absent key leaves the registry unchanged.

```lua
RemovePlayerActionRegistryKey(actionKey: int64): void
```

## Parameters

- `actionKey` (int64): 64-bit key of the action to remove from the registry.

## Returns

No return value.

## Notes

Experimental client call.
