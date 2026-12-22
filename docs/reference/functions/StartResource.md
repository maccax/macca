---
name: StartResource
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# StartResource

Starts a resource, on the server and for every player.

```lua
StartResource(resourceName: string): boolean
```

## Parameters

- `resourceName` (string): Name of a resource in the resources folder.

## Returns

True when the resource runs after the call, false when it could not start.

## Notes

Server only. Already running: true, and nothing changes; use ExecuteCommand('ensure name') to restart it. The reason of a failure is written to the console.

## Example

```lua
if GetResourceState('garage') == 'stopped' then StartResource('garage') end
```

See also: StopResource, GetResourceState, ExecuteCommand
