---
name: GetPlayerItemInteractionTarget
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetPlayerItemInteractionTarget

Looks up a target during selected item interactions. Also check that the returned entity is valid.

```lua
GetPlayerItemInteractionTarget(player: uint32): (boolean, Entity)
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.

## Returns

- `result` (boolean): Looks up a target during selected item interactions. Also check that the returned entity is valid.
- `interactionTargetOut` (Entity): Sixteen-byte entity reference to validate after success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, interactionTargetOut = GetPlayerItemInteractionTarget(0)
print(result, interactionTargetOut)
```
