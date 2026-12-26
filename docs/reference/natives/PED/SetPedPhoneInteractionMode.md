---
name: SetPedPhoneInteractionMode
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedPhoneInteractionMode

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedPhoneInteractionMode(PlayerPedId(), 0)
```
