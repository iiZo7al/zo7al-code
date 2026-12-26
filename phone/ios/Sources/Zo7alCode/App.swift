import Tauri
import UIKit
import tauri_plugin_barcode_scanner

@_silgen_name("start_app") func startApp()

@main struct Main {
    static func main() { startApp() }
}
