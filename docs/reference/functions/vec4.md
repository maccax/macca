---
name: vec4
kind: function
category: MATH
status: stable
confidence: verified
---

# vec4

Builds a four-component vector from numbers or vectors in argument order. Alias of vector4.

```lua
vec4(...: components): vector4
```

## Parameters

- `...` (components): Provide numeric components or vectors in coordinate order.

## Returns

A vector with x, y, z and w components.

## Notes

Client and server. A single numeric component is repeated on all axes. Otherwise, missing components are padded with zeros and extra ones are discarded.

## Example

```lua
local v = vec4(1, 2, 3, 4)
print(v.w)
```

See also: vector4
