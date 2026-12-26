---
name: RemovePlayerActionRegistryKey
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# RemovePlayerActionRegistryKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
