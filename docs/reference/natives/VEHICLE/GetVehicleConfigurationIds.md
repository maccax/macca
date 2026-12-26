---
name: GetVehicleConfigurationIds
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleConfigurationIds

Lists vehicle configuration IDs for the selected category.

```lua
GetVehicleConfigurationIds(ids: integer, excludeCaptured: boolean): table
```

## Parameters

- `ids` (integer): 0. The game makes the list itself: you receive it.
- `excludeCaptured` (boolean): True excludes the directly captured category. False selects it.

## Returns

- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
for _, id in ipairs(GetVehicleConfigurationIds(0, true)) do print(id) end
```
