---
name: Promise:next
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Promise:next

Attaches callbacks for fulfillment and rejection and chains their result.

```lua
Promise:next(onResolved: function?, onRejected: function?): Promise
```

## Parameters

- `onResolved` (function?): Function called with the resolved value.
- `onRejected` (function?): Function called with the rejection reason.

## Returns

A new promise following the callbacks’ return or error.

## Notes

Client and server. Call this method on a promise instance.

## Example

```lua
local p = promise.new()
local nextValue = p:next(function(v) return v + 1 end)
p:resolve(1)
print(Macca.Await(nextValue))
```

See also: promise.new, Macca.Await
