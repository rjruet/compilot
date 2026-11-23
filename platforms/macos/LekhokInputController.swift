import Cocoa
import InputMethodKit

/// macOS InputMethodKit shell.
///
/// The controller owns no prediction logic. It buffers Latin keys, asks the
/// shared Rust core for Bengali or a candidate, and commits text through the
/// client. The bridge below is the only native/Core seam and must be replaced
/// by the generated UniFFI bindings when the macOS target is built.
protocol LekhokCoreBridge {
    func transliterate(_ latin: String, scheme: String) -> String
    func predict(beforeCaret: String, appId: String) -> [String]
}

final class CoreBridgePlaceholder: LekhokCoreBridge {
    func transliterate(_ latin: String, scheme: String) -> String {
        // TODO(macos): link the same static library Android/Windows use.
        latin
    }

    func predict(beforeCaret: String, appId: String) -> [String] {
        []
    }
}

final class LekhokInputController: IMKInputController {
    private let core: LekhokCoreBridge = CoreBridgePlaceholder()
    private var buffer = ""
    private var scheme = "avro"

    override func handle(_ event: NSEvent!, client sender: Any!) -> Bool {
        guard let event, event.type == .keyDown else { return false }
        let client = sender as? IMKTextInput

        if event.keyCode == 53 { // Escape
            buffer.removeAll()
            return true
        }
        if event.keyCode == 51 { // Backspace
            if !buffer.isEmpty {
                buffer.removeLast()
                return true
            }
            return false
        }
        if event.keyCode == 49 { // Space
            guard !buffer.isEmpty else { return false }
            commit(core.transliterate(buffer, scheme: scheme), to: client)
            buffer.removeAll()
            return true
        }
        if let characters = event.characters, !characters.isEmpty,
           characters.unicodeScalars.allSatisfy({ $0.isASCII && CharacterSet.letters.contains($0) }) {
            buffer.append(characters)
            return true
        }
        return false
    }

    private func commit(_ text: String, to client: IMKTextInput?) {
        guard !text.isEmpty else { return }
        client?.insertText(text, replacementRange: NSRange(location: NSNotFound, length: 0))
    }
}

@main
final class LekhokInputApp: NSObject, NSApplicationDelegate {
    private var server: IMKServer?

    func applicationDidFinishLaunching(_ notification: Notification) {
        // The bundle's Info.plist registers the input method and connection.
        server = IMKServer(name: "LekhokInputMethod_Connection", bundleIdentifier: nil)
    }
}
