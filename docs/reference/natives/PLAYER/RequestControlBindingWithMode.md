---
name: RequestControlBindingWithMode
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# RequestControlBindingWithMode

Requests a control binding in a given mode and returns an ID.

```lua
RequestControlBindingWithMode(bindingHash: Hash, mode: integer, bindingOptions: bytes[8]): uint32
```

## Parameters

- `bindingHash` (Hash): Selected control hash.
- `mode` (integer): Extra selection, 2 observed.
- `bindingOptions` (bytes[8]): Eight-byte block for control options.

## Returns

Requests a control binding in a given mode and returns an ID.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingHash: selected control hash
-- mode: extra selection, 2 observed
-- bindingOptions: eight-byte block for control options
print(RequestControlBindingWithMode(bindingHash, mode, bindingOptions))
```
