---
name: vector4
kind: function
category: MATH
status: stable
confidence: verified
---

# vector4

Builds a four-component vector from numbers or vectors in argument order.

```lua
vector4(...: components): vector4
```

## Parameters

- `...` (components): Provide numeric components or vectors in coordinate order.

## Returns

A vector with x, y, z and w components.

## Notes

Client and server. A single numeric component is repeated on all axes. Otherwise, missing components are padded with zeros and extra ones are discarded.

## Example

```lua
local v = vector4(1, 2, 3, 4)
print(v.w)
```

See also: vector3
