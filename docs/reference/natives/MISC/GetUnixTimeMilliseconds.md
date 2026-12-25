---
name: GetUnixTimeMilliseconds
kind: native
category: MISC
status: experimental
confidence: verified
---

# GetUnixTimeMilliseconds

Returns the Unix time in milliseconds as a 64-bit integer.

```lua
GetUnixTimeMilliseconds(): int64
```

## Returns

Returns the Unix time in milliseconds as a 64-bit integer.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetUnixTimeMilliseconds())
```
