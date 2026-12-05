import QtQuick 2.12
import QtQuick.Layouts 1.3
import Lomiri.Components 1.3

import "layout.js" as KeyLayout

// Types text written with the phone's own keyboard on the computer.
Item {
    id: root

    property var backend

    function send() {
        // Include the word the input method is still composing.
        Qt.inputMethod.commit()
        var text = input.text + (enterSwitch.checked ? "\n" : "")
        var skipped = backend.typeText(text)
        if (skipped < 0)
            return
        input.text = ""
        message.text = skipped > 0
            ? i18n.tr("%1 character could not be typed with the %2 keyboard layout.",
                      "%1 characters could not be typed with the %2 keyboard layout.",
                      skipped).arg(skipped).arg(KeyLayout.find(backend.layout).name)
            : ""
    }

    ColumnLayout {
        anchors {
            fill: parent
            margins: units.gu(2)
        }
        spacing: units.gu(2)

        TextArea {
            id: input

            Layout.fillWidth: true
            Layout.fillHeight: true
            placeholderText: i18n.tr("Text to type on the computer (keyboard layout: %1)")
                .arg(KeyLayout.find(root.backend.layout).name)
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: units.gu(1)

            Switch {
                id: enterSwitch
            }

            Label {
                Layout.fillWidth: true
                text: i18n.tr("Press Enter after the text")
                wrapMode: Text.Wrap
            }

            Button {
                text: i18n.tr("Send")
                color: theme.palette.normal.positive
                enabled: input.text.length > 0 || input.inputMethodComposing
                onClicked: root.send()
            }
        }

        Label {
            id: message

            Layout.fillWidth: true
            visible: text.length > 0
            wrapMode: Text.Wrap
        }
    }
}
