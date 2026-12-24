---
name: GetPedItemInteractionTargetData
kind: native
category: TASK
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
local found, data = GetPedItemInteractionTargetData(PlayerPedId())
if found then print(#data) end
```
