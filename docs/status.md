# Status

Nothing is in flight. [Issue #162](https://github.com/dmytro-yemelianov/Nava/issues/162), a bot's long games beside C, is on pause by the owner's decision of 2027-01-01. Its work is not in `main`: 294 of 312 recorded games replay whole, and 39 repairs of the engine still need their tests and findings. It goes on when the owner says so.

The six repairs of [issue #161](https://github.com/dmytro-yemelianov/Nava/issues/161) (F269 to F274) are in `main` and not released yet: v2.2.1 waits for #162. After #162 come [#166](https://github.com/dmytro-yemelianov/Nava/issues/166), [#167](https://github.com/dmytro-yemelianov/Nava/issues/167) and [#168](https://github.com/dmytro-yemelianov/Nava/issues/168); other work is chosen from the backlog.

Latest release: [v2.2.0](https://github.com/dmytro-yemelianov/Nava/releases/tag/v2.2.0), a window to watch an agent play ([issue #160](https://github.com/dmytro-yemelianov/Nava/issues/160)). Plans, reviews and measurements written before v2.0.0 keep the old name, NetHackED. Of 4281 recorded scenes 4280 replay whole; `bf-statue` differs by decision ([F231](findings.md)).

## Open, for later milestones

The backlog is the [open issues](https://github.com/dmytro-yemelianov/Nava/issues); a divergence from C is also a row of [findings.md](findings.md).

## Waiting on the owner

The issues with the label [`owner`](https://github.com/dmytro-yemelianov/Nava/issues?q=is%3Aopen+label%3Aowner).

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
