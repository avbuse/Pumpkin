# Future Enhancement Ideas

These 35 items were planned for an `enhanced-functionality` branch. They are parked. They are not scheduled, and there is no `enhanced-functionality` branch for now.

If one of them is picked up later, it should ship off by default behind a config flag. With the flag off, the server stays on vanilla behaviour. The original task notes remain under `docs/tasks/`.

## Phase B. Opt-in performance and scheduling

- **B-05 Sleep idle hoppers.** Skip hopper transfer work when the hopper, source, and destination have not changed, and wake on inventory, redstone, or neighbour changes.
- **B-09 Per-player load caps and delayed unload.** Cap in-flight chunk loads and generates per player, and delay unloading a chunk that was in view a moment ago.
- **B-14 Pregenerate command.** Add `/pumpkin pregen` for a radius around a centre, using the existing generation pool, without rewriting chunks that already exist.
- **B-16 Outbound packet priority.** Give each connection an urgent queue and a bulk queue, drain urgent first, and cap logins that have not finished configuration.
- **B-18 Region section ownership.** Map each chunk section to a region id so a later region tick has a stable ownership map. The default stays a single region.
- **B-19 Tick entities sequentially inside a region.** Tick each region to completion with a stable entity order. Multi-region mode may tick different regions at the same time.
- **B-20 MSPT governor.** When enabled, lower view and simulation distance while MSPT stays above an admin limit, and raise them again after MSPT recovers.
- **B-21 Alternate Current as an opt-in redstone engine.** Keep vanilla dust as the default, and offer Alternate Current as a second implementation that changes update order.
- **B-22 Entity activation range.** When enabled, skip AI for mobs outside a per-type range unless a player is close, they are in water, or they have a target.
- **B-25 Async locate.** Run `/locate` on the worker pool and deliver the result on a later tick, matching a synchronous search for the same seed.
- **B-27 Anti-xray.** When enabled, hide ores in chunks sent to a client until that client has line of sight. The server world stays unchanged.
- **B-30 Vanilla experience-orb merge, then an opt-in clump.** Match vanilla orb merging as the default, then add an optional clump behind a flag.

## Phase C. Admin commands

- **C-01 Sethome and home.** Save a named home and teleport back. Commands stay unregistered while the flag is off.
- **C-02 Teleport request.** Request a teleport to another player, with accept, deny, and expiry.
- **C-03 Warps.** Let an operator set named warps that players can teleport to.
- **C-04 Mute and slowmode.** Mute a player or set a chat delay. Chat stays unchanged while the flag is off.
- **C-05 Join message and starter kit.** Send a configurable join message and give a new player a starter stack once.
- **C-06 Tab header and footer.** Send a configurable tab header and footer on join and when an operator changes it.
- **C-07 Nicknames.** Let an operator set a display name for tab and chat while the real name still works in commands and bans.
- **C-08 One claim per player.** Let a player claim one cuboid that others cannot break or place in.
- **C-09 Operator vanish.** Hide a vanished operator from other players' entity and tab lists.
- **C-10 Back.** Return a player to the last death or the last teleport this command stored.

## Phase D. Proximity voice, web map, audit log, and session replay

- **D-01 Voice protocol note.** Document Simple Voice Chat and Plasmo Voice from public docs, including licences, without pasting their source.
- **D-02 Voice plugin-channel handshake.** When voice is enabled, answer the setup channel with a session secret and UDP endpoint.
- **D-03 Voice UDP socket.** Bind the configured UDP port, accept only packets with a secret from D-02, and leave the Minecraft port up if bind fails.
- **D-04 Proximity fanout and mute.** Forward accepted voice payloads to authenticated players inside the configured distance, and drop a muted speaker.
- **D-05 Top-down map tiles from loaded chunks.** Render loaded chunks into squaremap-style 2D tiles.
- **D-06 Embedded map HTTP server.** Serve tiles and one HTML page from an HTTP port bound to localhost by default.
- **D-07 Live player markers.** Expose online player positions as JSON the page can poll, omitting vanished players if that feature exists.
- **D-08 Map access control.** Require a configured token, keep localhost bind as the default, and do not log the token.
- **D-09 Audit and replay privacy defaults.** Add config keys defaulted so nothing is recorded, and document retention and rollback limits.
- **D-10 Block change log.** When enabled, append survival place and break rows without logging container contents.
- **D-11 Lookup and rollback command.** Let an operator query the block log and roll rows back, logging the rollback itself.
- **D-12 Session recording format.** When enabled, record one player's positions and logged block changes under a documented folder layout with a size cap.
- **D-13 Replay export.** Export one recording and play positions and block changes back on a test server. Do not claim ReplayMod compatibility without checking a published format.
