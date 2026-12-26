---
name: GetPedItemInteractionTargetData
kind: native
category: TASK
status: stable
confidence: strong
---

# GetPedItemInteractionTargetData

Copies the available data for the current item interaction target. The populated fields depend on the target type. Returns false without a valid target.

```lua
GetPedItemInteractionTargetData(ped: Ped): (boolean, bytes[64])
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

- `result` (boolean): Copies the available data for the current item interaction target. The populated fields depend on the target type. Returns false without a valid target.
- `interactionTargetData` (bytes[64]): Zero-initialized 64-byte buffer aligned to sixteen. May contain an entity, two codes and two vectors depending on target type.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, interactionTargetData = GetPedItemInteractionTargetData(PlayerPedId())
print(result, interactionTargetData)
```
