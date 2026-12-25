---
name: RequestControlBinding
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# RequestControlBinding

Requests a control binding with options and returns an ID.

```lua
RequestControlBinding(bindingHash: Hash, bindingOptions: bytes[8]): uint32
```

## Parameters

- `bindingHash` (Hash): Selected control hash.
- `bindingOptions` (bytes[8]): Eight-byte block for control options.

## Returns

Requests a control binding with options and returns an ID.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingHash: selected control hash
-- bindingOptions: eight-byte block for control options
print(RequestControlBinding(bindingHash, bindingOptions))
```
