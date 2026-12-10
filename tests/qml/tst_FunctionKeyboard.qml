import QtQuick 2.12
import QtTest 1.2
import Lomiri.Components 1.3
import "../../qml"
import "../../qml/layout.js" as Layout

// The alternative keyboard with the function, editing and navigation keys,
// with a backend that records what would be sent to the computer and latches
// modifiers as the real one does.
//
// TestCase is never visible, and neither is what it contains, so the view
// is created in this item instead.
Item {
    id: root

    width: units.gu(45)
    height: units.gu(60)

    TestCase {
        id: testCase

        name: "FunctionKeyboard"
        when: windowShown

        Component {
            id: viewComponent

            KeyboardView {
                anchors.fill: parent
                rows: Layout.functionKeyboard
                rowWidth: Layout.functionKeyboardWidth

                // Belongs to the view, so it is destroyed with it and not
                // before.
                backend: QtObject {
                    property var calls: []
                    property string layout: "us"
                    property int latchedModifiers: 0

                    function modifierBit(code) {
                        return { ControlLeft: 0x01, ShiftLeft: 0x02, AltLeft: 0x04, MetaLeft: 0x08 }[code] || 0
                    }

                    function press(code) {
                        calls.push("press " + code)
                        latchedModifiers ^= modifierBit(code)
                    }

                    function release(code) {
                        calls.push("release " + code)
                        // Latched modifiers are released with the next key.
                        if (!modifierBit(code))
                            latchedModifiers = 0
                    }
                }
            }
        }

        property var backend
        property var view

        function init() {
            view = createTemporaryObject(viewComponent, root)
            backend = view.backend
            waitForRendering(view)
        }

        function key(code) {
            var found = findChild(view, "key_" + code)
            verify(found, code + " not found")
            return found
        }

        function tap(item, x, y) {
            touchEvent(item).press(0, item, x, y).commit()
            touchEvent(item).release(0, item, x, y).commit()
        }

        function tapKey(code) {
            var k = key(code)
            tap(k, k.width / 2, k.height / 2)
        }

        function test_rowsFillTheWidth() {
            var rows = Layout.functionKeyboard
            for (var i = 0; i < rows.length; i++) {
                var width = rows[i].reduce(function (sum, k) { return sum + k.width }, 0)
                fuzzyCompare(width, Layout.functionKeyboardWidth, 1e-9, "row " + i)
            }
        }

        function test_keysAreShown_data() {
            var codes = ["Escape", "Tab", "Backspace", "Space", "Enter", "Insert", "Delete",
                         "Home", "End", "PageUp", "PageDown",
                         "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight",
                         "ShiftLeft", "ControlLeft", "MetaLeft", "AltLeft"]
            for (var n = 1; n <= 12; n++)
                codes.push("F" + n)
            return codes.map(function (code) { return { tag: code, code: code } })
        }

        function test_keysAreShown(data) {
            var k = key(data.code)
            verify(k.visible)
            compare(k.opacity, 1)
            var topLeft = k.mapToItem(view, 0, 0)
            verify(topLeft.x >= 0 && topLeft.y >= 0, "starts outside the view")
            verify(topLeft.x + k.width <= view.width + 0.5, "ends right of the view")
            verify(topLeft.y + k.height <= view.height + 0.5, "ends below the view")
            verify(k.width >= units.gu(5), "narrower than 5 grid units: " + k.width)
        }

        function test_tapSendsKey() {
            tapKey("F5")
            tapKey("PageDown")
            tapKey("ArrowLeft")

            compare(backend.calls, ["press F5", "release F5", "press PageDown", "release PageDown",
                                    "press ArrowLeft", "release ArrowLeft"])
        }

        function test_latchedModifierAppliesToNextKey() {
            tapKey("AltLeft")
            compare(key("AltLeft").active, true)
            tapKey("F4")

            compare(backend.calls, ["press AltLeft", "release AltLeft", "press F4", "release F4"])
            compare(key("AltLeft").active, false)
        }

        function test_gapIsNotAKey() {
            // Left of the up arrow, above the left arrow, there is no key.
            var up = key("ArrowUp")
            var point = up.mapToItem(view, -view.keyUnit / 2, up.height / 2)
            tap(view, point.x, point.y)

            compare(backend.calls, [])
        }
    }
}
