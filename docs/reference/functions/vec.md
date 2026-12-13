---
name: vec
kind: function
category: MATH
status: stable
confidence: verified
---

# vec

Constructs a vector whose dimension equals the number of arguments, from two through four.

```lua
vec(...: components): vector
```

## Parameters

- `...` (components): Provide numeric components or vectors in coordinate order.

## Returns

Two-, three- or four-component vector.

## Notes

Client and server.

## Example

```lua
local v = vec(1, 2, 3)
print(v.z)
```

See also: vector3
