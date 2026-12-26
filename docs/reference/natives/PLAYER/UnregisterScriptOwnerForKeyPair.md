---
name: UnregisterScriptOwnerForKeyPair
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# UnregisterScriptOwnerForKeyPair

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes the current owner from a key pair. Ignores a zero second key.

```lua
UnregisterScriptOwnerForKeyPair(bindingFirst: integer, bindingSecond: integer): void
```

## Parameters

- `bindingFirst` (integer): First key in the shared binding registry.
- `bindingSecond` (integer): Second registry key. Use a nonzero key to allow removal.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
UnregisterScriptOwnerForKeyPair(bindingFirst, bindingSecond)
```
