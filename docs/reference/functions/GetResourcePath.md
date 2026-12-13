---
name: GetResourcePath
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# GetResourcePath

Looks up the base directory of a known resource.

```lua
GetResourcePath(resourceName: string): string?
```

## Parameters

- `resourceName` (string): Registered resource name, such as GetCurrentResourceName().

## Returns

Resource directory, or nil if unknown.

## Notes

Client and server.

## Example

```lua
local resourcePath = GetResourcePath(GetCurrentResourceName())
```

See also: GetCurrentResourceName
