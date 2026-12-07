import QtQuick 2.12
import QtTest 1.2
import Lomiri.Components 1.3
import "../../qml"

// Gestures on the trackpad in MouseView, with a backend that records what
// would be sent to the computer. Touches are simulated with several fingers,
// which a mouse cannot do in desktop mode.
//
// TestCase is never visible, and neither is what it contains, so the view
// is created in this item instead.
Item {
    id: root

    width: units.gu(45)
    height: units.gu(75)

    TestCase {
        id: testCase

        name: "MouseView"
        when: windowShown

        Component {
            id: backendComponent

            // Records the calls MouseView makes, in order.
            QtObject {
                property var calls: []

                function record(name, args) {
                    calls.push({ name: name, args: args })
                }

                function press(button) { record("press", [button]) }
                function release(button) { record("release", [button]) }
                function click(button) { record("click", [button]) }
                function moveBy(dx, dy) { record("moveBy", [dx, dy]) }
                function scrollBy(vertical, horizontal) { record("scrollBy", [vertical, horizontal]) }
            }
        }

        Component {
            id: viewComponent

            MouseView {
                anchors.fill: parent
            }
        }

        property var backend
        property var view
        property var pad

        function initTestCase() {
            // Qt.labs.settings needs these to save MouseView's settings.
            Qt.application.organization = "keytether-tests"
            Qt.application.domain = "keytether.test"
        }

        function init() {
            backend = createTemporaryObject(backendComponent, testCase)
            view = createTemporaryObject(viewComponent, root, { backend: backend })
            waitForRendering(view)
            pad = findChild(view, "trackpad")
            verify(pad, "trackpad not found")
            // Settings are kept between tests: start with natural scrolling.
            var naturalScrolling = findChild(view, "naturalScrollingSwitch")
            if (!naturalScrolling.checked)
                mouseClick(naturalScrolling)
            compare(naturalScrolling.checked, true)
            backend.calls = []
        }

        // The calls with the given name, in order.
        function callsTo(name) {
            return backend.calls.filter(function (call) { return call.name === name })
        }

        // Sum of one argument over the calls with the given name.
        function total(name, index) {
            return callsTo(name).reduce(function (sum, call) { return sum + call.args[index] }, 0)
        }

        // Moves the given fingers, already on the pad at `points` (by finger id),
        // by (dx, dy) in `steps` steps, and returns their new positions.
        function dragFingers(points, dx, dy, steps) {
            var touch = touchEvent(pad)
            for (var step = 0; step < steps; step++) {
                for (var id in points) {
                    points[id] = Qt.point(points[id].x + dx / steps, points[id].y + dy / steps)
                    touch.move(Number(id), pad, points[id].x, points[id].y)
                }
                touch.commit()
            }
            return points
        }

        function test_tapClicksLeft() {
            touchEvent(pad).press(0, pad, 100, 100).commit()
            touchEvent(pad).release(0, pad, 100, 100).commit()

            compare(callsTo("click").length, 1)
            compare(callsTo("click")[0].args[0], "left")
            compare(callsTo("moveBy").length, 0)
        }

        function test_twoFingerTapClicksRight() {
            touchEvent(pad).press(0, pad, 100, 100).press(1, pad, 160, 100).commit()
            touchEvent(pad).release(0, pad, 100, 100).release(1, pad, 160, 100).commit()

            compare(callsTo("click").length, 1)
            compare(callsTo("click")[0].args[0], "right")
            compare(callsTo("scrollBy").length, 0)
        }

        function test_twoFingersLiftedOneByOneClickRight() {
            touchEvent(pad).press(0, pad, 100, 100).press(1, pad, 160, 100).commit()
            touchEvent(pad).release(1, pad, 160, 100).stationary(0).commit()
            compare(callsTo("click").length, 0, "clicked before the last finger was lifted")
            touchEvent(pad).release(0, pad, 100, 100).commit()

            compare(callsTo("click").length, 1)
            compare(callsTo("click")[0].args[0], "right")
        }

        function test_longPressIsNotAClick() {
            touchEvent(pad).press(0, pad, 100, 100).commit()
            wait(view.tapTime + 100)
            touchEvent(pad).release(0, pad, 100, 100).commit()

            compare(callsTo("click").length, 0)
        }

        function test_oneFingerDragMovesPointer() {
            touchEvent(pad).press(0, pad, 50, 100).commit()
            var points = dragFingers({ 0: Qt.point(50, 100) }, 100, 0, 20)
            touchEvent(pad).release(0, pad, points[0].x, points[0].y).commit()

            verify(total("moveBy", 0) > 100, "moved " + total("moveBy", 0) + " counts to the right")
            compare(total("moveBy", 1), 0)
            compare(callsTo("scrollBy").length, 0)
            compare(callsTo("click").length, 0, "a drag is not a tap")
        }

        function test_twoFingerDragDownScrollsUpWithNaturalScrolling() {
            touchEvent(pad).press(0, pad, 100, 50).press(1, pad, 160, 50).commit()
            var points = dragFingers({ 0: Qt.point(100, 50), 1: Qt.point(160, 50) },
                                     0, 4 * view.scrollStep, 16)
            touchEvent(pad).release(0, pad, points[0].x, points[0].y)
                .release(1, pad, points[1].x, points[1].y).commit()

            // Content follows the fingers: moving them down scrolls up, which
            // is a positive wheel movement.
            fuzzyCompare(total("scrollBy", 0), 4, 0.001)
            fuzzyCompare(total("scrollBy", 1), 0, 0.001)
            compare(callsTo("moveBy").length, 0, "scrolling moved the pointer")
            compare(callsTo("click").length, 0, "a scroll is not a tap")
        }

        function test_twoFingerDragRightPansLeftWithNaturalScrolling() {
            touchEvent(pad).press(0, pad, 50, 100).press(1, pad, 50, 160).commit()
            var points = dragFingers({ 0: Qt.point(50, 100), 1: Qt.point(50, 160) },
                                     2 * view.scrollStep, 0, 8)
            touchEvent(pad).release(0, pad, points[0].x, points[0].y)
                .release(1, pad, points[1].x, points[1].y).commit()

            fuzzyCompare(total("scrollBy", 0), 0, 0.001)
            fuzzyCompare(total("scrollBy", 1), -2, 0.001)
            compare(callsTo("moveBy").length, 0)
        }

        function test_traditionalScrollingReversesDirection() {
            var naturalScrolling = findChild(view, "naturalScrollingSwitch")
            mouseClick(naturalScrolling)
            compare(naturalScrolling.checked, false)
            backend.calls = []

            touchEvent(pad).press(0, pad, 100, 50).press(1, pad, 160, 50).commit()
            var points = dragFingers({ 0: Qt.point(100, 50), 1: Qt.point(160, 50) },
                                     2 * view.scrollStep, 4 * view.scrollStep, 16)
            touchEvent(pad).release(0, pad, points[0].x, points[0].y)
                .release(1, pad, points[1].x, points[1].y).commit()

            fuzzyCompare(total("scrollBy", 0), -4, 0.001)
            fuzzyCompare(total("scrollBy", 1), 2, 0.001)
        }

        function test_fingerLeftAfterScrollDoesNotMovePointer() {
            touchEvent(pad).press(0, pad, 100, 50).press(1, pad, 160, 50).commit()
            var points = dragFingers({ 0: Qt.point(100, 50), 1: Qt.point(160, 50) },
                                     0, 2 * view.scrollStep, 8)
            touchEvent(pad).release(1, pad, points[1].x, points[1].y).stationary(0).commit()
            backend.calls = []

            points = dragFingers({ 0: points[0] }, 80, 80, 8)
            touchEvent(pad).release(0, pad, points[0].x, points[0].y).commit()

            compare(callsTo("moveBy").length, 0)
            compare(callsTo("scrollBy").length, 0)
            compare(callsTo("click").length, 0)
        }

        function test_holdButtonWhileMovingDrags() {
            var leftButton = findChild(view, "leftButton")
            verify(leftButton, "left button not found")

            var button = touchEvent(leftButton)
            button.press(0, leftButton, leftButton.width / 2, leftButton.height / 2).commit()
            touchEvent(pad).press(1, pad, 50, 100).stationary(0).commit()
            var touch = touchEvent(pad)
            for (var x = 55; x <= 150; x += 5)
                touch.move(1, pad, x, 100).stationary(0).commit()
            touchEvent(pad).release(1, pad, 150, 100).stationary(0).commit()
            touchEvent(leftButton).release(0, leftButton, leftButton.width / 2,
                                           leftButton.height / 2).commit()

            var names = backend.calls.map(function (call) { return call.name })
            compare(names[0], "press")
            compare(backend.calls[0].args[0], "left")
            compare(names[names.length - 1], "release")
            compare(backend.calls[names.length - 1].args[0], "left")
            verify(total("moveBy", 0) > 0, "the pointer did not move while the button was held")
            compare(callsTo("click").length, 0)
        }

        function test_buttonsPressAndRelease() {
            var names = ["left", "middle", "right"]
            for (var i = 0; i < names.length; i++) {
                var button = findChild(view, names[i] + "Button")
                verify(button, names[i] + " button not found")
                touchEvent(button).press(0, button, button.width / 2, button.height / 2).commit()
                touchEvent(button).release(0, button, button.width / 2, button.height / 2).commit()
            }

            compare(backend.calls.map(function (call) { return call.name + " " + call.args[0] }),
                    ["press left", "release left", "press middle", "release middle",
                     "press right", "release right"])
        }
    }
}
