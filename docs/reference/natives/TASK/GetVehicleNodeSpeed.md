---
name: GetVehicleNodeSpeed
kind: native
category: TASK
status: stable
confidence: strong
---

# GetVehicleNodeSpeed

Returns the speed associated with a road node, or -1 if unavailable. It may differ from the posted limit.

```lua
GetVehicleNodeSpeed(nodeId: integer, useMph: boolean): number
```

## Parameters

- `nodeId` (integer): Road network node ID.
- `useMph` (boolean): True applies a factor of 2.237 for miles per hour. False keeps metres per second.

## Returns

The road node's speed, possibly different from the posted limit, or -1 if unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleNodeSpeed(0, true))
```
