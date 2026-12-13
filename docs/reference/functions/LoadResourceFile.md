---
name: LoadResourceFile
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# LoadResourceFile

Reads a file inside a resource. Client reads require inclusion in the manifest’s files list.

```lua
LoadResourceFile(resourceName: string, fileName: string): string?
```

## Parameters

- `resourceName` (string): Registered resource name, such as GetCurrentResourceName().
- `fileName` (string): File path relative to the named resource. It must stay inside that resource.

## Returns

File contents as a byte string, or nil if unavailable. The size limit is 64 MiB.

## Notes

Client and server.

## Example

```lua
local data = LoadResourceFile(GetCurrentResourceName(), "settings.json")
if data then print(#data) end
```

See also: SaveResourceFile
