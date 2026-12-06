# Security

## Report a problem

Do not open a public issue for a security problem. Use GitHub private vulnerability reporting on this repository (Security tab, "Report a vulnerability"). If it is not available, open an issue that asks for a private contact. Do not put details in that issue.

Please tell us what you did, what you expected and what happened. We answer when we can. This is a small project with one maintainer, so we promise no response time.

## Scope

nomac is a wrapper. It runs `x86sim` and, by default, `sudo -n -u iossim`. nomac never runs a command as root. Keep these points in mind:

- The only sudo rule nomac needs is one that is limited to the sandbox user, for example `YOUR_LOGIN ALL=(iossim) NOPASSWD: ALL` in `/etc/sudoers.d/nomac`. Do not give nomac a rule for root.
- `nomac run PATH.app` copies the app into the sandbox inbox. Your login reads the source and the sandbox user writes the copy. nomac refuses a path that is not a readable `.app` folder or that has characters other than letters, digits and `._-` in its name.

- x86Sim is young and unaudited by us. We suggest you run it as a separate sandbox user with a locked password. See `scripts/00-create-sandbox-user.sh`.
- `nomac build` patches files. Run it only on a throwaway copy of your app.
- `nomac mcp` gives an agent control of the simulator and its screenshots. Treat the agent as a user of that phone.
- Set `NOMAC_DENY` to stop `shot` from saving screens that show private names. `shot` checks the screen before and after the picture. The check reads the accessibility text only (labels, values, ids), not the pixels: text inside an image or a web view without accessibility text is not found. The `nomac x86sim` passthrough refuses `screenshot` and `recordVideo`, so the check cannot be skipped that way.
- `shot` writes its temporary file in a new private folder (mode 700, made with `mktemp -d`) under `~/.cache/nomac` of the user that runs x86Sim, and removes the folder after.
- nomac writes a call log to `~/.cache/nomac/trace.jsonl` with mode 600. For `type`, `fill` and `set-value`, the log keeps the verb and the length of the text, not the text. Other arguments (targets, labels, URLs, paths) are in the log. Do not share it without a check.
- Start Metro with `nomac metro DIR`. It binds to 127.0.0.1:8081. `x86sim dev metro` and `x86sim dev run` start a Metro that listens on all interfaces, so the `nomac x86sim` passthrough refuses `dev metro` (except `--stop`).
- Never put secrets into flow files.

Problems inside x86Sim, Darling or other projects belong in their own repositories.
