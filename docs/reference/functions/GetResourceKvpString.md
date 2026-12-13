---
name: GetResourceKvpString
kind: function
category: KVP
status: stable
confidence: verified
---

# GetResourceKvpString

Reads a stored string for this resource and side.

```lua
GetResourceKvpString(key: string): string?
```

## Parameters

- `key` (string): Key name within the current store or metadata collection.

## Returns

String or nil for a missing key or a different stored type.

## Notes

Client and server.

## Example

```lua
print(GetResourceKvpString("ui:theme"))
```

See also: SetResourceKvp
