---
name: promise.all
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# promise.all

Waits for every promise in an array, preserving the input order.

```lua
promise.all(promises: Promise[]): Promise
```

## Parameters

- `promises` (Promise[]): Array of input promises indexed from 1.

## Returns

Promise of the ordered results. If any input rejects, the result rejects with the array of outcomes.

## Notes

Client and server.

## Example

```lua
local p = promise.new()
p:resolve(42)
print(Macca.Await(promise.all({p}))[1])
```

See also: promise.new, Macca.Await
