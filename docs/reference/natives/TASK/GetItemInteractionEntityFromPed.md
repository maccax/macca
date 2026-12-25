---
name: GetItemInteractionEntityFromPed
kind: native
category: TASK
status: stable
confidence: verified
---

# GetItemInteractionEntityFromPed

Returns the entity used in the ped's selected item interaction.

```lua
GetItemInteractionEntityFromPed(ped: Ped, slotIndex: integer): Entity
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `slotIndex` (integer): Interaction slot to query on the ped. Observed values include 0.

## Returns

The entity used in the ped's selected item interaction.

## Notes

Client only. Seen in game on 25/12/2026: with 0, the object TaskItemInteraction put in the hand, on 100 movements.

## Example

```lua
print(GetItemInteractionEntityFromPed(PlayerPedId(), 0))
```
