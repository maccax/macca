---
name: NavmeshRequestPath
kind: native
category: PATH
status: experimental
confidence: strong
---

# NavmeshRequestPath

Requests a navigation path for a ped between two points and returns the request ID.

```lua
NavmeshRequestPath(ped: Ped, start: vector3, destination: vector3, nodeFlags: integer): integer
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `start` (vector3): Starting point in world coordinates.
- `destination` (vector3): Endpoint in world coordinates.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed. Observed examples include 1, 15, 25.

## Returns

ID used to inspect or release the path request.

## Notes

Client only.

See also: NavmeshClearRequestedPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints
