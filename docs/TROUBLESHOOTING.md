# Troubleshooting

These errors were seen with nomac 0.2 and x86Sim 0.11.0 on one machine. Run `nomac doctor` first. It names the next fix.

| What you see | Cause | Fix |
|---|---|---|
| `x86sim check` fails: "Apple's simulator parts (SimulatorHID, CoreSimulatorBridge) are not set up". Exit 1, "not ready: fix the FAIL lines first". | The SDK step was not done. | Run `x86sim dev setup sdk --xip PATH_TO_Xcode.xip`. You download the .xip from Apple. Run `x86sim check` again. |
| `x86sim: unknown command version` | x86Sim 0.11.0 has no `version` command. | Read the `VERSION` file of the install (`usr/share/x86sim/VERSION`). nomac does this itself. Set `NOMAC_X86SIM_DIR` to the extracted AppImage folder. |
| `check` warns "GPU CPU (llvmpipe)" | The computer draws with the CPU. | This is expected on a machine with no usable Vulkan GPU. The screen is slow. |
| `check` warns "Runtime iOS 27.2 ... no AOT image" | The ahead-of-time image is not built. | Build it with x86Sim's `aot` command. In our test it took 73 s. Boot went from 127 s to 87 s. |
| `x86sim aot update` says "nothing to pre-translate yet" | This command alone builds nothing. | Use the `aot ... build` command from the x86Sim docs. |
| `saved save work home` says "work is running: stop it first" | A running phone cannot be saved. | Run `nomac down`, then save. |
| A restored saved state is not fast. Icons still load after `wait home`. | A saved state is a disk state, not a RAM snapshot. | Plan for a normal boot time. Wait until the home screen is complete before you tap. |
| `ax-inspect` says "no element at 200 400" | No element is at that point. | Run `nomac look` and use a real `label` or `ref`. |
| Boot log: "hot set wants 2252 MB, slab holds 1736 MB" | The AOT image keeps only part of the hot code. | This is a log line from x86Sim. It did not stop our boots. |
| `nomac up` refuses to start | Memory is short. | Close other programs. One phone needs about 3.34 GB at boot with an AOT image. It grew to 5.9 GB, with a peak of 10.4 GB, during a long build session. |
| Exit 3 or 4 from any command | The device is busy or slow. | Run `nomac settle`. Try once more. Do not retry fast. |
| `shot` fails with a `redact` error | A name on your deny list is on screen. | Change the screen. Or edit `NOMAC_DENY`. `--allow-private` skips the check. The check reads accessibility text, not pixels. |
| `x86sim device delete NAME --stop` leaves a root-owned folder in `~/.cache/x86sim/a64prefix-NAME.workdir` | The installed Darling is too old for `darling remove-workdir`. | Reinstall Darling, or remove the folder as root. Check the path before you run any delete command. |
| Running x86Sim 0.11.0 changes the links under `~/.local/share/x86sim` | 0.11.0 re-points `cli`, `host`, `linux`, `tools` and `tests` to its own folder. | To go back to 0.8.1, run the 0.8.1 AppRun. We did not test this. |

## Known limits

No camera. No microphone by default. Google ML Kit works on x86Sim 0.12.0 or newer; `nomac build` links it by default there. See [../README.md](../README.md).

## More help

- The manual build and its failure lookup: [WRITEUP.md](WRITEUP.md).
- Patches: [PATCHES.md](PATCHES.md).
- Every nomac call is logged to `~/.cache/nomac/trace.jsonl`. Read it before you open an issue.
