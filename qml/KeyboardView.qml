import QtQuick 2.12
import Lomiri.Components 1.3

import "layout.js" as Layout

// Full on-screen keyboard, labelled for the computer's keyboard layout.
// Modifiers are latched: tap Ctrl, then C, to send Ctrl+C. Fn switches to
// the function and navigation keys.
Item {
    id: root

    property var backend
    property bool fnLayer: false

    readonly property var rows: Layout.rows(fnLayer, backend.layout)
    readonly property real keyUnit: width / 15
    readonly property real rowHeight: Math.min(height / rows.length, units.gu(9))
    readonly property int shiftBits: backend.modifierBit("ShiftLeft") | backend.modifierBit("ShiftRight")
    readonly property bool shifted: (backend.latchedModifiers & shiftBits) !== 0

    Column {
        anchors {
            left: parent.left
            right: parent.right
            bottom: parent.bottom
        }

        Repeater {
            model: root.rows

            Row {
                property var keys: modelData

                anchors.horizontalCenter: parent.horizontalCenter

                Repeater {
                    model: keys

                    KeyButton {
                        readonly property int modifierBit: root.backend.modifierBit(modelData.code)

                        width: root.keyUnit * modelData.width
                        height: root.rowHeight
                        code: modelData.code
                        keyLabel: modelData.label
                        shiftKeyLabel: modelData.shiftLabel
                        special: modelData.special === true
                        shifted: root.shifted
                        active: modelData.fn
                            ? root.fnLayer
                            : (root.backend.latchedModifiers & modifierBit) !== 0

                        onKeyDown: root.backend.press(code)
                        onKeyUp: root.backend.release(code)
                        onClicked: {
                            if (modelData.fn)
                                root.fnLayer = !root.fnLayer
                        }
                    }
                }
            }
        }
    }
}
