---
name: SetResourceKvpFloatNoSync
kind: function
category: KVP
status: stable
confidence: verified
---

# SetResourceKvpFloatNoSync

Stores a persistent floating-point value for this resource and side. Alias of SetResourceKvpFloat.

```lua
SetResourceKvpFloatNoSync(key: string, value: number): void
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
SetResourceKvpFloatNoSync("ui:scale", 0.85)
```

See also: SetResourceKvpFloat
