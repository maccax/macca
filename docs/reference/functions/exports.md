---
name: exports
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# exports

Makes a function callable by other resources on the same side.

```lua
exports(exportName: string, handler: function): void
```

## Parameters

- `exportName` (string): Public name under which the function can be called.
- `handler` (function): Lua function to run when the operation is dispatched.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
exports("getVersion", function() return 1 end)
```

See also: GetCurrentResourceName
