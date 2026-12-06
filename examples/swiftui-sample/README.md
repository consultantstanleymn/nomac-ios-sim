# swiftui-sample

A neutral SwiftUI test app. It builds on Linux against the iOS 27 SDK and runs on x86Sim.
The flows in `../../flows/` drive it with `nomac`.

| Screen | What it does |
|---|---|
| Home | iOS version, a greeting (English or French), Liquid Glass button, appearance, language, camera check |
| Form | Name and Email fields. Save shows "Saved" |
| List | 60 items. Each item opens a detail screen ("Detail of Item N") |
| Deep link | `sample://detail/N` opens item N |
| Keychain | Save and read one secret. Shows the OSStatus on error |
| Location | Asks for permission, shows "Lat ..., Lon ..." |

Build and run (as the user that owns the x86Sim install):

    nomac build /path/to/a/copy/of/swiftui-sample
    nomac run /path/to/a/copy/of/swiftui-sample/xtool/SwiftUISample.app

Bundle id: `com.example.SwiftUISample`.

Check the SDK that the binary records:

    nomac sdk xtool/SwiftUISample.app
    # platform iossimulator, sdk 27.0, minos 27.0

License: MIT, the same as the repository.
