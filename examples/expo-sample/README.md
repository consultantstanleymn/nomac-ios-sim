# expo-sample

A neutral Expo test app for nomac. It builds on Linux and runs on x86Sim with the Expo dev client.

Origin: `npx create-expo-app@latest` (Expo SDK 58, React Native 0.88, Expo Router native tabs).
Then these changes:

- A third tab, Tests, with links to the test screens and a reload marker for the Fast Refresh flow.
- Stack screens: Form (name, email, Save shows "Saved"), List (60 items), Detail (`/detail/N`), Keychain (`expo-secure-store`), Location (`expo-location`).
- URL scheme `sample`, so `sample://detail/7` opens item 7.
- `expo-dev-client`. No ML Kit.

Build, start Metro and run (as the user that owns the x86Sim install):

    nomac build /path/to/a/copy/of/expo-sample
    nomac metro /path/to/a/copy/of/expo-sample      # binds to 127.0.0.1:8081; stop: nomac metro --stop
    nomac run /path/to/a/copy/of/expo-sample/build/ExpoSample.app

Bundle id: `com.example.exposample`. Do not set `CI=1` for Metro: it turns off Fast Refresh.

License: the template code is MIT, copyright 650 Industries, Inc. (Expo). See `LICENSE`.
The changes listed above are MIT, the same as the repository.
