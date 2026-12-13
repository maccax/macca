---
name: Promise:reject
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Promise:reject

Rejects a pending promise with the supplied reason.

```lua
Promise:reject(reason: any): Promise
```

## Parameters

- `reason` (any): Rejection reason delivered to the rejection callback.

## Returns

The receiving promise.

## Notes

Client and server. Call this method on a promise instance.

## Example

```lua
local p = promise.new()
p:reject("unavailable")
p:next(nil, function(why) print(why) end)
```

See also: promise.new, Macca.Await
