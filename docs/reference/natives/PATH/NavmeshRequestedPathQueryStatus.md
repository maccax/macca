---
name: NavmeshRequestedPathQueryStatus
kind: native
category: PATH
status: stable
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

Status 0 for an unknown or nonpositive path ID, otherwise 1 or 2 according to the request state. Code 2 corresponds to the request's -1 state field.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(NavmeshRequestedPathQueryStatus(0))
```

See also: NavmeshClearRequestedPath, NavmeshRequestPath, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints
