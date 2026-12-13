---
name: GetResourceKvpInt
kind: function
category: KVP
status: stable
confidence: verified
---

# GetResourceKvpInt

Reads a stored integer for this resource and side.

```lua
GetResourceKvpInt(key: string): integer
```

## Parameters

- `key` (string): Key name within the current store or metadata collection.

## Returns

Integer or 0 for a missing key or another stored type.

## Notes

Client and server.

## Example

```lua
print(GetResourceKvpInt("ui:page"))
```

See also: SetResourceKvpInt
