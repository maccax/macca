---
name: GetNumResourceMetadata
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# GetNumResourceMetadata

Counts the manifest values belonging to a metadata key.

```lua
GetNumResourceMetadata(resourceName: string, key: string): integer
```

## Parameters

- `resourceName` (string): Registered resource name, such as GetCurrentResourceName().
- `key` (string): Key name within the current store or metadata collection.

## Returns

Number of entries, or 0 when none are found.

## Notes

Client and server.

## Example

```lua
print(GetNumResourceMetadata(GetCurrentResourceName(), "author"))
```

See also: GetResourceMetadata
