---
name: GetVehicleNodeSpeed
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetVehicleNodeSpeed

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the speed associated with a road node, or -1 if unavailable. It may differ from the posted limit.

```lua
GetVehicleNodeSpeed(nodeId: integer, useMph: boolean): number
```

## Parameters

- `nodeId` (integer): Road network node ID.
- `useMph` (boolean): True applies a factor of 2.237 for miles per hour. False keeps metres per second.

## Returns

Returns the speed associated with a road node, or -1 if unavailable. It may differ from the posted limit.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetVehicleNodeSpeed(nodeId, useMph)
```
