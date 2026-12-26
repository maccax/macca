---
name: ClearPedInteractionFlag
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearPedInteractionFlag

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears one interaction option on the ped.

```lua
ClearPedInteractionFlag(ped: Ped, interactionIndex: uint32): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `interactionIndex` (uint32): Known interaction index from 0 to 127.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- interactionIndex: known interaction index from 0 to 127
ClearPedInteractionFlag(PlayerPedId(), interactionIndex)
```
