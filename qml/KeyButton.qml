import QtQuick 2.12
import Lomiri.Components 1.3

// One key of the on-screen keyboard. Each key handles its own touch point,
// so several keys can be held at the same time.
Item {
    id: key

    property string code
    property string keyLabel
    property string shiftKeyLabel: keyLabel
    property bool shifted: false
    // Highlights a latched modifier or an active layer key.
    property bool active: false
    property bool special: false
    readonly property bool down: touchArea.down

    // Emitted when the key goes down and up, with its code.
    signal keyDown(string code)
    signal keyUp(string code)
    // Emitted when the key is released normally (not cancelled).
    signal clicked()

    Rectangle {
        anchors.fill: parent
        anchors.margins: units.dp(2)
        radius: units.dp(4)
        color: key.active ? theme.palette.normal.activity
            : key.down ? theme.palette.selected.base
            : key.special ? theme.palette.normal.base
            : theme.palette.normal.foreground

        Label {
            anchors.centerIn: parent
            width: parent.width - units.gu(0.5)
            height: parent.height
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            fontSizeMode: Text.Fit
            minimumPixelSize: units.gu(1)
            font.pixelSize: Math.min(key.special ? units.gu(1.75) : units.gu(2.5), parent.height * 0.45)
            text: key.shifted ? key.shiftKeyLabel : key.keyLabel
            color: key.active ? theme.palette.normal.activityText
                : key.down ? theme.palette.selected.baseText
                : key.special ? theme.palette.normal.baseText
                : theme.palette.normal.foregroundText
        }
    }

    MultiPointTouchArea {
        id: touchArea

        property bool down: false

        anchors.fill: parent
        maximumTouchPoints: 1

        function finish(clicked) {
            if (!down)
                return
            down = false
            if (key.code)
                key.keyUp(key.code)
            if (clicked)
                key.clicked()
        }

        onPressed: {
            down = true
            if (key.code)
                key.keyDown(key.code)
        }
        onReleased: finish(true)
        onCanceled: finish(false)
    }
}
