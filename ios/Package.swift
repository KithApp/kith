// swift-tools-version: 6.0

import PackageDescription

let frameworks = [
    "AudioToolbox", "AVFoundation", "CoreAudio", "CoreGraphics", "CoreMedia", "CoreVideo",
    "GLKit", "Metal", "MetalKit", "Network", "QuartzCore", "Security", "SystemConfiguration",
    "UIKit", "VideoToolbox",
]

let package = Package(
    name: "Kith",
    platforms: [.iOS(.v18)],
    products: [
        .library(name: "Kith", targets: ["Kith"]),
        .library(name: "KithWidget", targets: ["KithWidget"]),
    ],
    targets: [
        .target(name: "kithFFI"),
        .target(
            name: "KithCore",
            dependencies: ["kithFFI"],
            swiftSettings: [.swiftLanguageMode(.v5)],
            linkerSettings: [
                .unsafeFlags(["-L\(Context.packageDirectory)/.library", "-Xlinker", "-ObjC"]),
                .linkedLibrary("kith"),
                .linkedLibrary("c++"),
                .linkedLibrary("sqlite3"),
            ] + frameworks.map { .linkedFramework($0) }
        ),
        .target(name: "KithActivity"),
        .target(
            name: "KithWidget",
            dependencies: ["KithActivity"],
            linkerSettings: [.unsafeFlags(["-Xlinker", "-u", "-Xlinker", "_main"])]
        ),
        .target(
            name: "Kith",
            dependencies: ["KithCore", "KithActivity"],
            swiftSettings: [.swiftLanguageMode(.v5)]
        ),
        .testTarget(
            name: "KithTests",
            dependencies: ["Kith"],
            swiftSettings: [.swiftLanguageMode(.v5)]
        ),
    ]
)
