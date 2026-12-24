---
name: netgraph
kind: command
where: F8
permission: none
---

# netgraph

Opens a live panel in the game: the round trip to the server, the packets lost, what comes in and goes out, and the last minute of traffic. netgraph 0 closes it, netgraph alone switches it. The Network button at the top of the F8 console does the same. Closed, it measures nothing.

```text
netgraph [1 | 0]
```

## Example

```text
netgraph 1
```
