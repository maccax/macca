---
name: CanStartItemInteraction
kind: native
category: TASK
status: experimental
confidence: guess
---

# CanStartItemInteraction

Checks whether the ped can start the described item interaction.

```lua
CanStartItemInteraction(ped: Ped, interactionData: record reference): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `interactionData` (record reference): Prepared data for this action, passed by reference. Its field layout is incomplete.

## Returns

true if the ped can start the described item interaction, otherwise false.

## Notes

Client only. No Lua binding for this reference layout. The interaction descriptor carries item settings and several one-byte options.

## Example

```lua
-- CanStartItemInteraction requires a typed binding for reference arguments.
```
