---
name: RegisterScriptOwnerForKeyPair
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# RegisterScriptOwnerForKeyPair

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Registers the current owner under a shared pair of keys.

```lua
RegisterScriptOwnerForKeyPair(bindingFirst: integer, bindingSecond: integer): void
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
RegisterScriptOwnerForKeyPair(bindingFirst, bindingSecond)
```
