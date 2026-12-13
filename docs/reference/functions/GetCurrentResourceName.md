---
name: GetCurrentResourceName
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# GetCurrentResourceName

Returns the name of the resource running the script.

```lua
GetCurrentResourceName(): string
```

## Returns

Current resource name.

## Notes

Client and server.

## Example

```lua
print(GetCurrentResourceName())
```

See also: GetInvokingResource
