---
name: StopResource
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# StopResource

Stops a resource, on the server and for every player.

```lua
StopResource(resourceName: string): boolean
```

## Parameters

- `resourceName` (string): Name of a running resource, its own included.

## Returns

True when it was running, false otherwise.

## Notes

Server only. The resources that depend on it stop too. onResourceStop runs first.

## Example

```lua
StopResource('event-halloween')
```

See also: StartResource, GetResourceState
