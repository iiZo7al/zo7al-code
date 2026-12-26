// swift-tools-version: 5.9
import PackageDescription

// The app is Rust and one page; Swift only holds Tauri's own iPhone parts and the few lines that start it.
// build.sh puts Tauri's parts (from the exact crates in Cargo.lock) and libzo7al_code_phone_lib.a in place first.
let package = Package(
    name: "Zo7alCode",
    platforms: [.iOS("16.0")],
    products: [.library(name: "Zo7alCode", targets: ["Zo7alCode"])],
    targets: [
        .target(name: "SwiftRs", exclude: ["LICENSE"]),
        .target(name: "Tauri", dependencies: ["SwiftRs"]),
        .target(name: "tauri-plugin-barcode-scanner", dependencies: ["Tauri"]),
        .target(
            name: "Zo7alCode",
            dependencies: ["Tauri", "tauri-plugin-barcode-scanner"],
            linkerSettings: [
                .unsafeFlags(["-L/root/zcode/phone-lib"]),
                .linkedLibrary("zo7al_code_phone_lib"),
                .linkedLibrary("c++"), .linkedLibrary("iconv"), .linkedLibrary("resolv"),
                .linkedFramework("AVFoundation"), .linkedFramework("CoreGraphics"), .linkedFramework("Metal"), .linkedFramework("QuartzCore"),
                .linkedFramework("Security"), .linkedFramework("SystemConfiguration"), .linkedFramework("UIKit"),
                .linkedFramework("WebKit"), .linkedFramework("UserNotifications"),
            ]
        ),
    ],
    swiftLanguageVersions: [.v5]
)
