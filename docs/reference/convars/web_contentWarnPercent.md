---
name: web_contentWarnPercent
kind: convar
set_with: set (server only)
default: 100
read_by: server
---

# web_contentWarnPercent

When the server starts, it names each file of a stream/ folder heavier than the heaviest of the game: its size, the triangles of a vehicle at each detail level, its images. 100 compares with the game itself, 200 with twice as much. The file is sent either way.

## Values

a number of percent; 0 turns it off

## Example

```cfg
set web_contentWarnPercent 100
```
