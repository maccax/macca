---
name: GetUnixTimeMilliseconds
kind: native
category: MISC
status: stable
confidence: verified
---

# GetUnixTimeMilliseconds

Returns the Unix time in milliseconds as a 64-bit integer.

```lua
GetUnixTimeMilliseconds(): int64
```

## Returns

The current timestamp in milliseconds since the epoch, as a 64-bit integer.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetUnixTimeMilliseconds())
```
