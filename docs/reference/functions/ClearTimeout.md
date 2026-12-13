---
name: ClearTimeout
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# ClearTimeout

Cancels a pending timer belonging to this resource.

```lua
ClearTimeout(timerId: integer): boolean
```

## Parameters

- `timerId` (integer): Timer handle returned by SetTimeout.

## Returns

true if cancellation succeeded, otherwise false.

## Notes

Client and server.

## Example

```lua
local id = SetTimeout(500, function() print("ready") end)
print(ClearTimeout(id))
```

See also: CreateThread, Wait, SetTimeout
