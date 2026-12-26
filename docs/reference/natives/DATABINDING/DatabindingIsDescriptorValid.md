---
name: DatabindingIsDescriptorValid
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingIsDescriptorValid

Checks whether the current data binding manager accepts the descriptor. Returns false if the manager is unavailable.

```lua
DatabindingIsDescriptorValid(descriptor: bytes[16], selector: integer): boolean
```

## Parameters

- `descriptor` (bytes[16]): Data binding descriptor passed by value.
- `selector` (integer): Final descriptor field, role not confirmed yet.

## Returns

Checks whether the current data binding manager accepts the descriptor. Returns false if the manager is unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- descriptor: data binding descriptor passed by value
-- selector: final descriptor field, role unconfirmed
print(DatabindingIsDescriptorValid(descriptor, selector))
```
