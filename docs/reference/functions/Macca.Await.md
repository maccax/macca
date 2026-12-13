---
name: Macca.Await
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Macca.Await

Waits for a promise and propagates its outcome. A pending promise requires a coroutine which can yield.

```lua
Macca.Await(promise: Promise): any
```

## Parameters

- `promise` (Promise): Promise to await in the calling coroutine.

## Returns

Resolved value, or a Lua error with the rejection reason.

## Notes

Client and server.

## Example

```lua
CreateThread(function()
    local p = promise.new()
    SetTimeout(1, function() p:resolve(42) end)
    print(Macca.Await(p))
end)
```

See also: promise.new, promise.all, promise.first
