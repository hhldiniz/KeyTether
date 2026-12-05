import QtQuick 2.12
import Lomiri.Components 1.3

// Shows whether the USB keyboard device is available, and the last error.
Rectangle {
    id: root

    property bool connected: false
    property string devicePath
    property string errorText

    readonly property bool failed: connected && errorText.length > 0

    height: label.implicitHeight + units.gu(2)
    color: !connected ? theme.palette.normal.base
        : failed ? theme.palette.normal.negative
        : theme.palette.normal.positive

    Label {
        id: label

        anchors {
            left: parent.left
            right: parent.right
            verticalCenter: parent.verticalCenter
            margins: units.gu(2)
        }
        wrapMode: Text.Wrap
        color: !root.connected ? theme.palette.normal.baseText
            : root.failed ? theme.palette.normal.negativeText
            : theme.palette.normal.positiveText
        text: !root.connected
            ? i18n.tr("Not connected: USB keyboard device not available (%1)").arg(root.devicePath)
            : root.failed ? root.errorText
            : i18n.tr("Connected (%1)").arg(root.devicePath)
    }
}
