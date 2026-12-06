# Legal note

This page is not legal advice. nomac is not affiliated with, endorsed by, or sponsored by Apple Inc. A lawyer must review your own case.

## The short version

- Apple's agreement authorises its software only on Apple-branded macOS computers.
- nomac and x86Sim run Apple's simulator files on Linux. That conflicts with the agreement wording.
- nomac ships no Apple files. You download them from Apple yourself.
- You are responsible for following Apple's terms.
- This project does not claim that your use is allowed.

## What Apple's agreement says

Source: "Xcode and Apple SDKs Agreement", https://www.apple.com/legal/sla/docs/xcode.pdf. Footer: "EA2002, 06/08/2026", 16 pages. We read it as text on 2026-12-06. Terms change. Read the current text yourself.

Preamble, where the software may be used:

> "AUTHORIZED ONLY FOR EXECUTION ON AN APPLE-BRANDED PRODUCT RUNNING MACOS."

Same place:

> "ANY OTHER DOWNLOAD OR USE OF APPLE SOFTWARE IS NOT AUTHORIZED AND IS IN BREACH OF THIS AGREEMENT."

Section 2.7, restrictions:

> "install, use or run the Apple Software or Apple Services on any non-Apple-branded computer or device, or to enable others to do so."

Section 2.5, copies:

> "attempting to run any part of the Apple Software on non-Apple-branded hardware."

Section 2.7, redistribution:

> "rent, lease, lend, upload to or host on any website or server, sell, redistribute, or sublicense the Apple Software"

Section 1, "Apple SDKs" includes simulators:

> "header files, APIs, libraries, simulators, and software (source code and object code) labeled as part of the iOS SDK"

## The conflict

The agreement ties use of Apple software, simulators included, to Apple-branded hardware that runs macOS. A Linux PC is not that. Section 2.7 also bars use "to enable others to do so". A tool that helps others run Apple files on Linux can fall under that wording. The risk falls on you, the user. It can also fall on this project.

## What nomac does and does not do

- nomac contains no Apple software. It contains no Apple runtime, SDK, Xcode file or Apple logo.
- nomac does not host or link to any copy of Apple files. The Docker file for CI holds no Apple files.
- Setup steps tell you to download the runtime and SDK from Apple. You do that. You accept Apple's terms when you do.
- nomac is a separate program. It calls `x86sim` and reads its output. See [LICENSES.md](LICENSES.md).

## What we did not read

- We found no separate terms for simulator runtime downloads. Apple help pages call runtimes optional Xcode components.
- We did not read the Apple Developer Program License Agreement.
- We did not read the licence text shown inside Xcode in full.
- We did not check other language versions or older versions of the agreement.

## Trademarks

iOS, iPhone, Xcode and macOS are trademarks of Apple Inc. This project uses these names only to describe compatibility. Screens in our docs come from sample apps.

## If you are unsure

Do not use nomac with Apple files. Read Apple's terms. Ask a lawyer. If you work for a company, ask the company.
