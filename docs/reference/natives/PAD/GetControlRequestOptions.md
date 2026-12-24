---
name: GetControlRequestOptions
kind: native
category: PAD
status: stable
confidence: strong
---

# GetControlRequestOptions

Returns two control option bytes packed into an unsigned 16-bit value, or zero when no record is found.

```lua
GetControlRequestOptions(controlHash: Hash): uint32
```

## Parameters

- `controlHash` (Hash): Control key used to look up the option pair.

## Returns

An unsigned 16-bit word (0-65535). Returns 0 when the identifier is missing.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetControlRequestOptions('input_jump'))
```
