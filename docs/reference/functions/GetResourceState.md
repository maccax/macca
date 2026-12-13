---
name: GetResourceState
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# GetResourceState

Reads the current lifecycle state of a named resource.

```lua
GetResourceState(resourceName: string): string
```

## Parameters

- `resourceName` (string): Registered resource name, such as GetCurrentResourceName().

## Returns

One of starting, started, stopping, stopped or missing.

## Notes

Client and server.

## Example

```lua
print(GetResourceState(GetCurrentResourceName()))
```

See also: GetCurrentResourceName
