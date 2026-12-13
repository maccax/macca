---
name: InventoryUseMissionInventory
kind: native
category: INVENTORY
status: experimental
confidence: guess
---

# InventoryUseMissionInventory

Requests a switch of mission-inventory mode.

```lua
InventoryUseMissionInventory(enabled: boolean, missionOption: in<MissionOption>, missionConfig: in<MissionConfig>): boolean
```

## Parameters

- `enabled` (boolean): Requested mission-inventory mode, true to enable or false to disable.
- `missionOption` (in<MissionOption>): Reference to a mode option. Its first byte is consumed. The valid values are unknown.
- `missionConfig` (in<MissionConfig>): Referenced configuration with a 32-bit key and flag bytes at offsets 4, 5 and 6. Their meanings are unresolved.

## Returns

True if the mission-inventory request succeeds.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventoryUseMissionInventory requires a typed game binding.
-- True if the mission-inventory request succeeds.
```
