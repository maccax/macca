---
name: NavmeshRequestedPathQueryStatus
kind: native
category: PATH
status: experimental
confidence: strong
---

# NavmeshRequestedPathQueryStatus

Returns the status code of an asynchronous path request.

```lua
NavmeshRequestedPathQueryStatus(path: integer): uint32
```

## Parameters

- `path` (integer): Request ID returned by NavmeshRequestPath. Use it within the script that owns the request.

## Returns

Status 0 for an unknown or nonpositive path ID, otherwise 1 or 2 according to the request state. Code 2 corresponds to the request’s −1 state field.

## Notes

Client only.

See also: NavmeshClearRequestedPath, NavmeshRequestPath, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints
