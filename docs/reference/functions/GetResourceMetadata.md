---
name: GetResourceMetadata
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# GetResourceMetadata

Reads one manifest value for a metadata key.

```lua
GetResourceMetadata(resourceName: string, key: string, index: integer = 0): string?
```

## Parameters

- `resourceName` (string): Registered resource name, such as GetCurrentResourceName().
- `key` (string): Key name within the current store or metadata collection.
- `index` (integer): Zero-based position in the requested list. Default is 0.

## Returns

Value string or nil if missing.

## Notes

Client and server.

## Example

```lua
print(GetResourceMetadata(GetCurrentResourceName(), "version", 0))
```

See also: GetNumResourceMetadata
