---
name: SetPedMovementMode
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedMovementMode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a movement mode. Modes 1 and 2 also change the ped configuration.

```lua
SetPedMovementMode(ped: Ped, mode: integer, force: boolean): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `mode` (integer): Requested mode from 0 to 4, with 0 observed on reset.
- `force` (boolean): True appears to allow a repeated request for the same mode.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- mode: requested mode from 0 to 4, with 0 observed on reset
SetPedMovementMode(PlayerPedId(), mode, true)
```
