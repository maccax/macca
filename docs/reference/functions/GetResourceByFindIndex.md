---
name: GetResourceByFindIndex
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# GetResourceByFindIndex

Looks up a resource at a zero-based index.

```lua
GetResourceByFindIndex(index: integer): string?
```

## Parameters

- `index` (integer): Zero-based position in the requested list.

## Returns

Resource name, or nil for an invalid index.

## Notes

Client and server.

## Example

```lua
for i = 0, GetNumResources() - 1 do print(GetResourceByFindIndex(i)) end
```

See also: GetCurrentResourceName
