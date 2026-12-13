---
name: norm
kind: function
category: MATH
status: stable
confidence: verified
---

# norm

Normalizes a vector while preserving its dimension and direction.

```lua
norm(vector: vector): vector
```

## Parameters

- `vector` (vector): Source vector with two, three or four components.

## Returns

Unit vector, or the original vector if its length is zero.

## Notes

Client and server.

## Example

```lua
local direction = norm(vector3(10, 0, 0))
print(direction.x)
```

See also: vector3
