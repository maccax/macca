---
name: promise.first
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# promise.first

Follows the first input promise to settle.

```lua
promise.first(promises: Promise[]): Promise
```

## Parameters

- `promises` (Promise[]): Array of input promises indexed from 1.

## Returns

Promise of the first resolution or rejection. An empty input leaves it pending.

## Notes

Client and server.

## Example

```lua
local p = promise.new()
p:resolve("ready")
print(Macca.Await(promise.first({p})))
```

See also: promise.new, Macca.Await
