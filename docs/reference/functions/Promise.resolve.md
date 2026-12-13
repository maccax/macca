---
name: Promise:resolve
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Promise:resolve

Resolves a pending promise with the supplied value or follows a supplied promise.

```lua
Promise:resolve(value: any): Promise
```

## Parameters

- `value` (any): Value in the type indicated by the signature.

## Returns

The receiving promise. Calls after settlement leave its result unchanged.

## Notes

Client and server. Call this method on a promise instance.

## Example

```lua
local p = promise.new()
p:resolve(42)
print(Macca.Await(p))
```

See also: promise.new, Macca.Await
