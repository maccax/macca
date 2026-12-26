---
name: InventoryUseMissionInventory
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# InventoryUseMissionInventory

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a switch of mission-inventory mode.

```lua
InventoryUseMissionInventory(enabled: boolean, missionOption: bytes[8], missionConfig: bytes[8]): boolean
```

## Parameters

- `enabled` (boolean): Requested mission-inventory mode, true to enable or false to disable.
- `missionOption` (bytes[8]): Reference to a mode option. Its first byte is consumed. The valid values are unknown.
- `missionConfig` (bytes[8]): Referenced configuration with a 32-bit key and flag bytes at offsets 4, 5 and 6. Their meanings are not known yet.

## Returns

True if the mission-inventory request succeeds.

## Notes

Client only.
