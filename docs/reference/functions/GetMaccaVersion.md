---
name: GetMaccaVersion
kind: function
category: RESOURCE
status: stable
confidence: verified
---

# GetMaccaVersion

Tells which version of Macca runs the script, to use a novelty only where it exists.

```lua
GetMaccaVersion(): string
```

## Returns

The version of Macca on this side, such as '0.4.1'.

## Notes

Client and server. A player and a server may run different versions. Compare the three numbers one by one, not the texts: 0.4.10 comes after 0.4.9.

## Example

```lua
-- Added in 0.4.1: older versions do not have the function at all.
local version = GetMaccaVersion and GetMaccaVersion() or '0.4.0'
local major, minor, patch = version:match('(%d+)%.(%d+)%.(%d+)')
print(tonumber(major), tonumber(minor), tonumber(patch))
```

See also: IsDuplicityVersion
