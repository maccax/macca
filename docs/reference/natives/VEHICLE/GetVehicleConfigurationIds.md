---
name: GetVehicleConfigurationIds
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetVehicleConfigurationIds

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Lists vehicle configuration IDs for the selected category.

```lua
GetVehicleConfigurationIds(ids: int64, excludeCaptured: boolean): int64
```

## Parameters

- `ids` (int64): Empty or valid managed list reference replaced with the IDs.
- `excludeCaptured` (boolean): True excludes the directly captured category. False selects it.

## Returns

Lists vehicle configuration IDs for the selected category.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetVehicleConfigurationIds(ids, excludeCaptured)
```
