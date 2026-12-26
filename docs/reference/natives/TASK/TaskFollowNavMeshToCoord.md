---
name: TaskFollowNavMeshToCoord
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskFollowNavMeshToCoord

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sends the ped to a destination using the navigation mesh.

```lua
TaskFollowNavMeshToCoord(ped: Ped, routeData: record reference): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `routeData` (record reference): Prepared data for this action, passed by reference. Its field layout is incomplete.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout. The navigation record includes a signed timeout in milliseconds. Zero and values below -1 are rejected. Lua needs a binding that owns the record.

## Example

```lua
-- TaskFollowNavMeshToCoord requires a typed binding for reference arguments.
```
