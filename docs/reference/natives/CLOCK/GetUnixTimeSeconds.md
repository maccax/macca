---
name: GetUnixTimeSeconds
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetUnixTimeSeconds

Returns the number of seconds since the Unix epoch.

```lua
GetUnixTimeSeconds(): uint32
```

## Returns

The number of seconds since the Unix epoch.

## Notes

Client only.

## Example

```lua
print(os.date("!%Y-%m-%d", GetUnixTimeSeconds()))
```

See also: GetRealWorldTime, GetSystemTime
