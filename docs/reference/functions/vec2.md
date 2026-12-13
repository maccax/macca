---
name: vec2
kind: function
category: MATH
status: stable
confidence: verified
---

# vec2

Builds a two-component vector from numbers or vectors in argument order. Alias of vector2.

```lua
vec2(...: components): vector2
```

## Parameters

- `...` (components): Provide numeric components or vectors in coordinate order.

## Returns

A vector with x and y components.

## Notes

Client and server. A single numeric component is repeated on all axes. Otherwise, missing components are padded with zeros and extra ones are discarded.

## Example

```lua
local p = vec2(3, 4)
print(p.x, p.y)
```

See also: vector2
