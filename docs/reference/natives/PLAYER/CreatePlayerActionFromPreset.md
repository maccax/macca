---
name: CreatePlayerActionFromPreset
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# CreatePlayerActionFromPreset

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a player action from a definition and additional options. Returns zero if the definition is missing.

```lua
CreatePlayerActionFromPreset(actionPreset: bytes[144]): integer
```

## Parameters

- `actionPreset` (bytes[144]): By-value block. Definition key first, target and options, managed lists at bytes 88, 96 and 104, managed text at 120.

## Returns

Creates a player action from a definition and additional options. Returns zero if the definition is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CreatePlayerActionFromPreset(actionPreset)
```
