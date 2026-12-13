---
name: GetSystemTime
kind: native
category: MISC
status: stable
confidence: strong
---

# GetSystemTime

Reads the system timer which can advance while updates to the simulation clock are skipped.

```lua
GetSystemTime(): integer
```

## Returns

Signed timer value in milliseconds.

## Notes

Client only. Behaviour across every kind of pause has not been established.

## Example

```lua
print(GetSystemTime())
```

See also: GetUnixTimeSeconds, GetSystemTimeStep
