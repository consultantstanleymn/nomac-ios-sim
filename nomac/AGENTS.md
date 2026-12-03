# nomac for AI agents

The loop: **run, look, do, expect, shot**.

1. `nomac status` once. If `device` is `off`, run `nomac up`. If it is `unresponsive`, run `nomac settle` and try again.
2. `nomac run BUNDLE_OR_APP` and wait for `"ready":true`.
3. `nomac look`. Read `elements`. Use `label` or `ref` as the target.
4. `nomac do tap "Label"` or `nomac do fill "Email=a@b.c" --submit`. Add `--verify` when you must know the screen changed.
5. `nomac expect "text"` after each step that matters. Exit 1 means the check failed.
6. `nomac shot out.png` for evidence.

Rules
- The simulator is slow. A tap can take seconds. Do not retry fast. Use `--timeout`, and `nomac settle` after a timeout.
- Read the `hint` field in an error. It says the next step.
- Do not publish a screenshot that shows private app names. Set `NOMAC_DENY`.
- Stop processes by PID. Do not set `CI=1` for Metro.
- No microphone, camera or ML Kit in the simulator.
