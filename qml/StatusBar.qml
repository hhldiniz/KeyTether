import QtQuick 2.12
import Lomiri.Components 1.3

// Shows whether the USB keyboard or mouse device is available, and the last
// error. While it is not, explains how to set it up.
Rectangle {
    id: root

    // Whether the device is the mouse rather than the keyboard.
    property bool mouseSection: false
    property bool connected: false
    property string devicePath
    property string errorText
    property string setupCommand

    readonly property bool failed: connected && errorText.length > 0

    height: layout.height + units.gu(2)
    color: !connected ? theme.palette.normal.base
        : failed ? theme.palette.normal.negative
        : theme.palette.normal.positive

    Column {
        id: layout

        anchors {
            left: parent.left
            right: parent.right
            verticalCenter: parent.verticalCenter
            margins: units.gu(2)
        }
        spacing: units.gu(1)

        Label {
            width: parent.width
            wrapMode: Text.Wrap
            color: !root.connected ? theme.palette.normal.baseText
                : root.failed ? theme.palette.normal.negativeText
                : theme.palette.normal.positiveText
            text: !root.connected
                ? (root.mouseSection
                   ? i18n.tr("Not connected: USB mouse device not available (%1)")
                   : i18n.tr("Not connected: USB keyboard device not available (%1)")).arg(root.devicePath)
                : root.failed ? root.errorText
                : i18n.tr("Connected (%1)").arg(root.devicePath)
        }

        Label {
            width: parent.width
            visible: !root.connected
            wrapMode: Text.Wrap
            textSize: Label.Small
            color: theme.palette.normal.baseText
            text: i18n.tr("To set it up, run this command in the Terminal app. Run it again after restarting the phone.")
        }

        Item {
            width: parent.width
            height: Math.max(command.height, copyButton.height)
            visible: !root.connected

            TextEdit {
                id: command

                anchors {
                    left: parent.left
                    right: copyButton.left
                    rightMargin: units.gu(1)
                    verticalCenter: parent.verticalCenter
                }
                readOnly: true
                selectByMouse: true
                wrapMode: TextEdit.WrapAnywhere
                font.family: "Ubuntu Mono"
                font.pixelSize: units.gu(1.75)
                color: theme.palette.normal.baseText
                text: root.setupCommand
            }

            Button {
                id: copyButton

                anchors {
                    right: parent.right
                    verticalCenter: parent.verticalCenter
                }
                text: i18n.tr("Copy")
                onClicked: Clipboard.push(root.setupCommand)
            }
        }
    }
}
