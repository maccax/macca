---
name: SaveResourceFile
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# SaveResourceFile

Writes data to a file inside the specified resource, creating parent directories as needed.

```lua
SaveResourceFile(resourceName: string, fileName: string, data: string, length: integer = -1): boolean
```

## Parameters

- `resourceName` (string): Registered resource name, such as GetCurrentResourceName().
- `fileName` (string): File path relative to the named resource. It must stay inside that resource.
- `data` (string): Bytes to write as a Lua string.
- `length` (integer): Maximum bytes to write. −1 or omission writes the entire string. At most the length of data is written. Default is -1.

## Returns

true if written, false on a failed write. Maximum 64 MiB per call.

## Notes

Server only.

## Example

```lua
local function savePreferences(jsonText)
    return SaveResourceFile(GetCurrentResourceName(), "preferences.json", jsonText, -1)
end
```

See also: LoadResourceFile
