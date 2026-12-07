import QtQuick 2.12
import QtQuick.Layouts 1.3
import Qt.labs.settings 1.0
import Lomiri.Components 1.3

// Trackpad and mouse buttons. Move the pointer with one finger, tap to
// click, tap with two fingers to right-click and drag with two fingers to
// scroll. Hold a button with one finger while moving with another to drag.
Item {
    id: root

    property var backend

    // Finger travel, in pixels, for one wheel detent.
    readonly property real scrollStep: units.gu(2)
    // Longest touch, in milliseconds, and farthest travel, in pixels, that
    // count as a tap.
    readonly property int tapTime: 250
    readonly property real tapSlop: units.gu(1)

    Settings {
        id: settings

        category: "Mouse"
        // Mouse counts per density-independent pixel of finger travel, before
        // acceleration.
        property real pointerSpeed: 1.5
        // Content follows the fingers when scrolling, as on the phone.
        property bool naturalScrolling: true
    }

    // Mouse counts for a finger movement of `delta` pixels on one axis, with
    // faster movements going farther.
    function pointerCounts(delta, distance) {
        var dp = units.dp(1)
        var acceleration = 1 + Math.min(distance / dp / 8, 2)
        return delta / dp * settings.pointerSpeed * acceleration
    }

    ColumnLayout {
        anchors {
            fill: parent
            margins: units.gu(1)
        }
        spacing: units.gu(1)

        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: units.gu(1)
            color: theme.palette.normal.base

            Label {
                anchors {
                    fill: parent
                    margins: units.gu(3)
                }
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
                wrapMode: Text.Wrap
                textSize: Label.Small
                color: theme.palette.normal.baseText
                text: i18n.tr("Move the pointer with one finger. Tap to click, tap with two fingers to right-click, and drag with two fingers to scroll.")
            }

            MultiPointTouchArea {
                id: pad
                objectName: "trackpad"

                // Fingers on the pad, and the most there were during the
                // current gesture.
                property int fingers: 0
                property int maxFingers: 0
                // Total finger travel and start time of the current gesture,
                // to tell taps apart.
                property real travel: 0
                property double startTime: 0
                // Last position of each finger, by point id.
                property var last: ({})

                anchors.fill: parent
                maximumTouchPoints: 2

                function reset() {
                    fingers = 0
                    last = {}
                }

                onPressed: {
                    if (fingers === 0) {
                        maxFingers = 0
                        travel = 0
                        startTime = Date.now()
                    }
                    for (var i = 0; i < touchPoints.length; i++) {
                        var point = touchPoints[i]
                        last[point.pointId] = Qt.point(point.x, point.y)
                    }
                    fingers += touchPoints.length
                    maxFingers = Math.max(maxFingers, fingers)
                }

                onUpdated: {
                    var dx = 0
                    var dy = 0
                    var moved = 0
                    for (var i = 0; i < touchPoints.length; i++) {
                        var point = touchPoints[i]
                        var previous = last[point.pointId]
                        if (!previous)
                            continue
                        dx += point.x - previous.x
                        dy += point.y - previous.y
                        moved++
                        last[point.pointId] = Qt.point(point.x, point.y)
                    }
                    if (moved === 0)
                        return
                    dx /= moved
                    dy /= moved
                    var distance = Math.sqrt(dx * dx + dy * dy)
                    travel += distance

                    if (fingers >= 2) {
                        var direction = settings.naturalScrolling ? 1 : -1
                        root.backend.scrollBy(direction * dy / root.scrollStep,
                                              -direction * dx / root.scrollStep)
                    } else if (maxFingers === 1) {
                        // After a two-finger scroll, the finger left on the
                        // pad does not move the pointer.
                        root.backend.moveBy(root.pointerCounts(dx, distance),
                                            root.pointerCounts(dy, distance))
                    }
                }

                onReleased: {
                    for (var i = 0; i < touchPoints.length; i++)
                        delete last[touchPoints[i].pointId]
                    fingers = Math.max(0, fingers - touchPoints.length)
                    if (fingers === 0 && travel < root.tapSlop
                            && Date.now() - startTime < root.tapTime)
                        root.backend.click(maxFingers >= 2 ? "right" : "left")
                }

                onCanceled: reset()
            }
        }

        Row {
            id: buttons

            readonly property var model: [
                { button: "left", label: i18n.tr("Left") },
                { button: "middle", label: i18n.tr("Middle") },
                { button: "right", label: i18n.tr("Right") }
            ]

            Layout.fillWidth: true
            Layout.preferredHeight: units.gu(7)

            Repeater {
                model: buttons.model

                KeyButton {
                    objectName: modelData.button + "Button"
                    width: buttons.width / buttons.model.length
                    height: buttons.height
                    code: modelData.button
                    keyLabel: modelData.label
                    special: true

                    onKeyDown: root.backend.press(code)
                    onKeyUp: root.backend.release(code)
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: units.gu(1)

            Label {
                text: i18n.tr("Speed")
            }

            Slider {
                Layout.fillWidth: true
                minimumValue: 0.5
                maximumValue: 4
                live: true
                value: settings.pointerSpeed
                function formatValue(v) {
                    return v.toFixed(1) + "×"
                }
                onValueChanged: settings.pointerSpeed = value
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: units.gu(1)

            Label {
                Layout.fillWidth: true
                text: i18n.tr("Natural scrolling")
                wrapMode: Text.Wrap
            }

            Switch {
                objectName: "naturalScrollingSwitch"
                checked: settings.naturalScrolling
                onCheckedChanged: settings.naturalScrolling = checked
            }
        }
    }
}
