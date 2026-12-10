import QtQuick 2.12
import Lomiri.Components 1.3

import "layout.js" as Layout

// Full on-screen keyboard, labelled for the computer's keyboard layout.
// Modifiers are latched: tap Ctrl, then C, to send Ctrl+C. Fn switches to
// the function and navigation keys.
//
// Set `rows` and `rowWidth` to show other keys, such as
// Layout.functionKeyboard.
Item {
    id: root

    property var backend
    property bool fnLayer: false

    // Rows of keys (layout.js), each adding up to `rowWidth` key units.
    property var rows: Layout.rows(fnLayer, backend.layout)
    property real rowWidth: 15

    readonly property real keyUnit: width / rowWidth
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

                        objectName: modelData.code ? "key_" + modelData.code : ""
                        width: root.keyUnit * modelData.width
                        height: root.rowHeight
                        // A gap keeps its place in the row but is not a key.
                        opacity: modelData.gap ? 0 : 1
                        enabled: !modelData.gap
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
