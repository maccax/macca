---
name: GetMaxWantedLevel
kind: native
category: POLICE
status: stable
confidence: verified
---

# GetMaxWantedLevel

Returns the current wanted-level ceiling in stars.

```lua
GetMaxWantedLevel(): integer
```

## Returns

The current wanted-level ceiling in stars.

## Notes

Client only.

## Example

```lua
print(GetMaxWantedLevel())
```

See also: EnableDispatchLaw2, SetWantedLevelForPed
