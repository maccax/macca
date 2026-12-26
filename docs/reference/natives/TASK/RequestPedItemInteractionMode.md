---
name: RequestPedItemInteractionMode
kind: native
category: TASK
status: experimental
confidence: probable
---

# RequestPedItemInteractionMode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a mode change for the ped's current item interaction.

```lua
RequestPedItemInteractionMode(ped: Ped, mode: integer, alternate: boolean): void
```

## Parameters

- `ped` (Ped): Live ped in the world.
- `mode` (integer): Requested interaction mode.
- `alternate` (boolean): Transition option, true selects 2 and false selects 0.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- mode: requested interaction mode
RequestPedItemInteractionMode(PlayerPedId(), mode, true)
```
