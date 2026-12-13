---
name: GetResourceKvpFloat
kind: function
category: KVP
status: stable
confidence: verified
---

# GetResourceKvpFloat

Reads a stored floating-point value for this resource and side.

```lua
GetResourceKvpFloat(key: string): number
```

## Parameters

- `key` (string): Key name within the current store or metadata collection.

## Returns

Number or 0.0 for a missing key or another stored type.

## Notes

Client and server.

## Example

```lua
print(GetResourceKvpFloat("ui:scale"))
```

See also: SetResourceKvpFloat
