---
name: GetNumResources
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# GetNumResources

Counts resources in the resource catalogue.

```lua
GetNumResources(): integer
```

## Returns

Resource count including stopped resources.

## Notes

Client and server.

## Example

```lua
print(GetNumResources())
```

See also: GetResourceByFindIndex, GetResourceState
