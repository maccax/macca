---
name: RegisterScriptOwnerForKeyPair
kind: native
category: PLAYER
status: stable
confidence: strong
---

# RegisterScriptOwnerForKeyPair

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterScriptOwnerForKeyPair(0, 0)
```
