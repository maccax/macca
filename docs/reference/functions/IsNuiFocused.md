---
name: IsNuiFocused
kind: function
category: NUI
status: stable
confidence: verified
---

# IsNuiFocused

Reads the focus flag last set by this resource.

```lua
IsNuiFocused(): boolean
```

## Returns

true if this resource requested keyboard focus.

## Notes

Client only.

## Example

```lua
print(IsNuiFocused())
```

See also: SetNuiFocus, SetNuiFocusKeepInput, IsNuiFocusKeepingInput
