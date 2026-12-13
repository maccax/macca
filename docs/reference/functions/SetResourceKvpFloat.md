---
name: SetResourceKvpFloat
kind: function
category: KVP
status: stable
confidence: verified
---

# SetResourceKvpFloat

Stores a persistent floating-point value for this resource and side.

```lua
SetResourceKvpFloat(key: string, value: number): void
```

## Parameters

- `key` (string): Key name within the current store or metadata collection.
- `value` (number): Value in the type indicated by the signature.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
SetResourceKvpFloat("ui:scale", 0.85)
```

See also: GetResourceKvpFloat
