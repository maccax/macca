---
name: SetPedPhoneInteractionMode
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedPhoneInteractionMode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes the mode of the active ped phone interaction.

```lua
SetPedPhoneInteractionMode(ped: Ped, mode: integer): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `mode` (integer): Phone mode, -1 to exit on the player path.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- mode: phone mode, -1 to exit on the player path
SetPedPhoneInteractionMode(PlayerPedId(), mode)
```
