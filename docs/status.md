# Status

**In flight: nothing.** M12, the comfort rules, is closed ([plan](superpowers/plans/2026-12-30-m12-comfort.md)); the next milestone is the owner's to choose.

Unreleased: the recorded scenes that differed from C. 4272 of 4286 are whole (4234 in v1.5.0); six of the others are not played, seven stop at a stub of the disclosure, and `bf-statue` differs by decision ([F231](findings.md)). The faults found are F263 to F267.

Latest release: [v1.5.0](https://github.com/dmytro-yemelianov/NetHackED/releases/tag/v1.5.0) (M12, [PR #115](https://github.com/dmytro-yemelianov/NetHackED/pull/115) and [PR #116](https://github.com/dmytro-yemelianov/NetHackED/pull/116)). The board of M12 is in the git history (`e96d746e9`).

## Open, for later milestones

Each open item is a row of [findings.md](findings.md) with its milestone.

## Waiting on the owner

Nothing.

The miwaniza profile's two `PreToolUse` guard hooks are redundant since M5b's K0 and stay until the owner removes them.
