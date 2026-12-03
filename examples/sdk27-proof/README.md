# sdk27-proof

A SwiftUI app built on Linux against the iOS 27 SDK (`iPhoneSimulator27.0.sdk`), with Liquid Glass.
It has no Mac, no Xcode app and no linker override.

    x86sim dev build .
    x86sim --phone work install xtool/Sdk27Proof.app
    x86sim --phone work launch com.example.Sdk27Proof

Check the SDK that the binary records:

    llvm-objdump --macho --private-headers xtool/Sdk27Proof.app/Sdk27Proof | grep -A4 LC_BUILD_VERSION
    # platform iossimulator, sdk 27.0, minos 27.0

![Screenshot](../../docs/img/sdk27-liquid-glass.png)
