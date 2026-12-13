---
name: promise.new
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# promise.new

Creates a pending promise. An optional executor receives that promise immediately.

```lua
promise.new(executor: function?): Promise
```

## Parameters

- `executor` (function?): Optional function receiving the new promise.

## Returns

A promise. An error in the executor rejects it.

## Notes

Client and server.

## Example

```lua
local p = promise.new(function(pending) pending:resolve(12) end)
print(Macca.Await(p))
```

See also: Macca.Await, Promise:resolve, Promise:reject
