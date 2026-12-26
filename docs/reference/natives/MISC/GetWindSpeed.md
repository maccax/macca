---
name: GetWindSpeed
kind: native
category: MISC
status: stable
confidence: strong
---

# GetWindSpeed

Returns the magnitude of the sampled wind vector.

```lua
GetWindSpeed(): number
```

## Returns

Nonnegative wind-vector magnitude. Physical speed units are not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWindSpeed())
```
