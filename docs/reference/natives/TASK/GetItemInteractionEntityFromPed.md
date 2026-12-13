---
name: GetItemInteractionEntityFromPed
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetItemInteractionEntityFromPed

Returns the entity used in the ped’s selected item interaction.

```lua
GetItemInteractionEntityFromPed(ped: Ped, slotIndex: integer): Entity
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `slotIndex` (integer): Interaction slot to query on the ped. Observed values include 0.

## Returns

The entity used in the ped’s selected item interaction.

## Notes

Client only.
