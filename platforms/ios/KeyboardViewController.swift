import UIKit

/// iOS keyboard extension scaffold (Phase 7).
///
/// Local-only by design: `RequestsOpenAccess` is off in Info.plist, there is no
/// network client, no cross-app context, and no microphone. The extension owns
/// only the candidate strip and Bengali transliteration; prediction comes from
/// the shared core once the static library is linked.
final class KeyboardViewController: UIInputViewController {
    private let candidateButton = UIButton(type: .system)
    private var buffer = ""

    override func viewDidLoad() {
        super.viewDidLoad()
        candidateButton.setTitle("Lekhok", for: .normal)
        candidateButton.addTarget(self, action: #selector(acceptCandidate), for: .touchUpInside)
        candidateButton.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(candidateButton)
        NSLayoutConstraint.activate([
            candidateButton.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 8),
            candidateButton.topAnchor.constraint(equalTo: view.topAnchor, constant: 8),
            candidateButton.heightAnchor.constraint(equalToConstant: 36),
        ])
        let row = UIStackView()
        row.axis = .horizontal
        row.spacing = 6
        row.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(row)
        NSLayoutConstraint.activate([
            row.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 8),
            row.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -8),
            row.bottomAnchor.constraint(equalTo: view.bottomAnchor, constant: -8),
            row.heightAnchor.constraint(equalToConstant: 44),
        ])
        for letter in ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"] {
            let button = UIButton(type: .system)
            button.setTitle(letter, for: .normal)
            button.addTarget(self, action: #selector(typeLetter(_:)), for: .touchUpInside)
            row.addArrangedSubview(button)
        }
    }

    @objc private func typeLetter(_ sender: UIButton) {
        guard let letter = sender.title(for: .normal) else { return }
        buffer.append(letter)
        textDocumentProxy.insertText(letter)
        candidateButton.setTitle("Lekhok: \(buffer)", for: .normal)
    }

    @objc private func acceptCandidate() {
        guard !buffer.isEmpty else { return }
        // TODO(ios): replace with the shared-core transliteration result.
        textDocumentProxy.deleteBackward()
        textDocumentProxy.insertText(buffer)
        buffer.removeAll()
        candidateButton.setTitle("Lekhok", for: .normal)
    }

    @objc func nextKeyboard() {
        advanceToNextInputMode()
    }
}
