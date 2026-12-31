# Following your server in Grafana

Your server can publish its measures on a page that [Prometheus](https://prometheus.io) reads and [Grafana](https://grafana.com) draws: players, load of the scripts, time and memory of each resource,
network, database, processor. Both are free, and you run them yourself: nothing goes through us.

It is off by default. Nobody needs it to run a server; `resmon` in the console already says which resource is heavy right now. Grafana tells you what happened at 9 pm, and since when, as long as it was already collecting: turn it on before you need it.

## Turn it on

1. In `secrets.cfg`, choose a key of 16 characters or more, then restart the server:

   ```
   set metrics_key "a-long-key-you-invented"
   ```

   The console answers with the address of the page, `http://<address>:<port>/metrics`: the port of the game, over TCP. Without this line, the page does not exist.

2. In `prometheus.yml`, add your server:

   ```yaml
   scrape_configs:
     - job_name: macca
       scrape_interval: 15s
       authorization:
         credentials: a-long-key-you-invented
       static_configs:
         - targets: ['127.0.0.1:30121']
   ```

   `127.0.0.1` is the machine Prometheus runs on: when it is another one, write the address of your server. Then restart Prometheus: its page `/targets` must say `UP` for `macca`.

3. In Grafana, add this Prometheus as a data source (the address of Prometheus, not the one of Macca), then **Dashboards > Import** and give it [grafana.json](grafana.json). With several servers, choose one at the top of the page.

   The names of the measures are checked against the server; the dashboard itself has not been seen in Grafana yet. If a panel stays empty, tell us which one.

## What the panels say

- **Scripts thread.** The share of the time the scripts are working. Under 60 %, all is well. Near 100 %, the server is full: ticks start late, and every player feels it at once.
- **Time per resource.** Which resource takes that time, and since when.
- **Network per resource.** Which resource fills your line. `eventmon` in the server console then says which event ([measuring.md](../scripting/measuring.md#on-the-server)).
- **Late ticks.** Something blocked the scripts for more than 150 ms. The server console says when.
- **Packets lost** and **Round trip**: when both rise for everybody together, it comes from the machine or its network, not from your scripts.

## Where to run Prometheus and Grafana

Not on the machine of the game if you can avoid it: they need a few hundred megabytes of memory, and when that machine has a problem you want them to be somewhere else.

The key travels in clear text, like the rest of this page: `http`, not `https`. Between two machines, go through a private network, a VPN or an SSH tunnel.

The page never names a player, nor shows an identifier or an address. It does show the names of your resources.

## Every measure

| Name | What it is |
|---|---|
| `macca_info` | versions of the server and of the game, as labels |
| `macca_players`, `macca_players_max`, `macca_players_waiting` | players, slots, players waiting at the door: for a slot, or for a resource to let them in |
| `macca_scripts_busy_seconds_total` | time the scripts thread has worked; its rate is the share in use |
| `macca_tick_seconds` | length of the ticks, as a histogram |
| `macca_ticks_late_total` | ticks that started more than 150 ms late |
| `macca_resource_seconds_total`, `macca_resource_memory_bytes` | time and memory of each resource (`resource`) |
| `macca_resource_sent_bytes_total` | what the events and the states of each resource sent to the players, counted once per player; not its files |
| `macca_database_queries_total`, `macca_database_seconds_total`, `macca_database_slow_total`, `macca_database_waiting` | database requests, the time they took, those of 200 ms or more, those waiting |
| `macca_network_bytes_total` | bytes of the game connection (`way`: `sent`, `received`) |
| `macca_network_packets_total`, `macca_network_packets_lost_total` | packets sent to the players, and those lost |
| `macca_network_round_trip_seconds` | round trip of the players (`quantile`: `0.5`, `0.95`) |
| `macca_voice_received_total`, `macca_voice_refused_total` | pieces of voice of 20 ms received from the players, 50 a second for each one who talks; those refused: a silenced player, or too many at once |
| `macca_voice_sent_total`, `macca_voice_sent_bytes_total` | those sent to the players who hear them, a voice heard by ten counting ten times; their bytes, already in the network |
| `macca_voice_busy_seconds_total` | time the thread of the voices has worked. These five are only there when the voices go through this server |
| `macca_files_web_bytes_total` | files downloaded before entering, through the port of the game or over the web; not in `macca_network_bytes_total` |
| `process_cpu_seconds_total`, `process_resident_memory_bytes`, `process_start_time_seconds` | the whole server |

Nothing is computed until the page is read. `web_enabled 0` closes it with the other web pages.
