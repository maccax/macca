---
name: IsNuiFocusKeepingInput
kind: function
category: NUI
status: stable
confidence: verified
---

# IsNuiFocusKeepingInput

Reads this resource's keep-input flag.

```lua
IsNuiFocusKeepingInput(): boolean
```

## Returns

true if this resource asked to keep gameplay input.

## Notes

Client only.

## Example

```lua
print(IsNuiFocusKeepingInput())
```

See also: SetNuiFocus, IsNuiFocused, SetNuiFocusKeepInput
