# Changelog

## 0.4.0

### Server
- Listens on this machine only by default. `HOLODECK_HOST` with a `HOLODECK_TOKEN` of 16 characters or more opens it further; clients then send `AUTH <token>` first.
- `refreshnpcs` is limited per minute (`HOLODECK_AI_CALLS_PER_MINUTE`, default 2).
- `HOLODECK_AI_URL` and `HOLODECK_AI_MODEL` choose another service, also a local one.
- Lines are limited in length and sessions in idle time.
- A name already in use is refused. Long names are cut correctly.
- Control characters are removed from input.
- Notes, mail and scripts have a size limit.

### Gauges and programs
- Low values are now bad where the red limit is below the yellow one (fleet health, serial rate).
- A gauge with no value shows "no reading". A value that is not a number is Red.
- `history` now ends with the current value, so jitter and trend no longer count the starting zero.
- `adjust` refuses values that are not finite.
- A program with critical readings no longer reports itself complete.
- The commanded rudder gauge no longer starts Red.

### Other
- Poker shuffles each hand. `deal` after the river ends the hand. No winner is scored.
- The evolver removes its own scripts after 100 ticks without firing. Falling trends use `trend<`.
- `tiles` no longer records the text of private messages. A failed tile write keeps the tiles.
- `chat` keeps the whole message. `fleet` reports an incomplete keeper reply as not shown.
