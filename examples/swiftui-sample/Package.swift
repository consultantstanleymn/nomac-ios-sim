// swift-tools-version: 6.0

import PackageDescription

let package = Package(
    name: "SwiftUISample",
    platforms: [
        .iOS("27.0"),
        .macOS(.v14),
        .tvOS(.v17),
        .watchOS(.v10),
        .visionOS(.v1),
    ],
    products: [
        // An xtool project should contain exactly one library product,
        // representing the main app.
        .library(
            name: "SwiftUISample",
            targets: ["SwiftUISample"]
        ),
    ],
    targets: [
        .target(
            name: "SwiftUISample"
        ),
    ]
)
