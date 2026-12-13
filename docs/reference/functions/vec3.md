---
name: vec3
kind: function
category: MATH
status: stable
confidence: verified
---

# vec3

Builds a three-component vector suitable for native positions, rotations and directions. Alias of vector3.

```lua
vec3(...: components): vector3
```

## Parameters

- `...` (components): Provide numeric components or vectors in coordinate order.

## Returns

A single-precision vector with x, y and z components.

## Notes

Client and server. A single numeric component is repeated on all axes. Otherwise, missing components are padded with zeros and extra ones are discarded.

## Example

```lua
local p = vec3(1, 2, 3)
print(p.z)
```

See also: vector3
