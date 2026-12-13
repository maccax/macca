---
name: vector2
kind: function
category: MATH
status: stable
confidence: verified
---

# vector2

Builds a two-component vector from numbers or vectors in argument order.

```lua
vector2(...: components): vector2
```

## Parameters

- `...` (components): Provide numeric components or vectors in coordinate order.

## Returns

A vector with x and y components.

## Notes

Client and server. A single numeric component is repeated on all axes. Otherwise, missing components are padded with zeros and extra ones are discarded.

## Example

```lua
local p = vector2(3, 4)
print(p.x, p.y)
```

See also: vector3
