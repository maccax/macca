---
name: RemovePlayerActionFlags
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# RemovePlayerActionFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes selected flags from an action and keeps all other flags.

```lua
RemovePlayerActionFlags(actionScope: bytes[48], actionBits: uint32): void
```

## Parameters

- `actionScope` (bytes[48]): Nonzero action key at the start, optional entity at offset 4 and position at offset 32. Without an entity or position, uses the shared setting.
- `actionBits` (uint32): Action option mask to change. Keep to known combinations.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RemovePlayerActionFlags(actionScope, actionBits)
```
