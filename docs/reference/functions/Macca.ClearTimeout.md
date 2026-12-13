---
name: Macca.ClearTimeout
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.ClearTimeout

Cancels a pending timer belonging to this resource. Alias of ClearTimeout.

```lua
Macca.ClearTimeout(timerId: integer): boolean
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
print(Macca.ClearTimeout(id))
```

See also: ClearTimeout
