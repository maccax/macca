---
name: GetInvokingResource
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# GetInvokingResource

Looks up the resource responsible for the current cross-resource call.

```lua
GetInvokingResource(): string?
```

## Returns

Calling resource name or nil outside that context.

## Notes

Client and server.

## Example

```lua
local caller = GetInvokingResource()
if caller then print(caller) end
```

See also: GetCurrentResourceName
