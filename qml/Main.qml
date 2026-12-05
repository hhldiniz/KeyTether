import QtQuick 2.12
import QtQuick.Window 2.2
import Lomiri.Components 1.3

import KeyTether 1.0

Window {
    id: window

    title: "KeyTether"
    width: units.gu(45)
    height: units.gu(75)
    visible: true
    color: theme.palette.normal.background

    MainView {
        anchors.fill: parent
        applicationName: "keytether.hhldiniz"
        anchorToKeyboard: true

        KeyboardBackend {
            id: backend

            Component.onCompleted: refresh()
        }

        // Retry while the USB keyboard device is not available.
        Timer {
            interval: 2000
            repeat: true
            running: !backend.connected
            onTriggered: backend.refresh()
        }

        // Never leave keys held down on the computer when the app goes to
        // the background.
        Connections {
            target: Qt.application
            onStateChanged: {
                if (Qt.application.state !== Qt.ApplicationActive && backend.connected)
                    backend.releaseAll()
            }
        }

        Page {
            anchors.fill: parent

            header: PageHeader {
                id: header

                title: "KeyTether"

                extension: Sections {
                    id: sections

                    anchors {
                        left: parent.left
                        bottom: parent.bottom
                    }
                    model: [i18n.tr("Keyboard"), i18n.tr("Text")]
                    onSelectedIndexChanged: {
                        if (backend.connected)
                            backend.releaseAll()
                    }
                }
            }

            StatusBar {
                id: statusBar

                anchors {
                    top: header.bottom
                    left: parent.left
                    right: parent.right
                }
                connected: backend.connected
                devicePath: backend.devicePath
                errorText: backend.lastError
                setupCommand: backend.setupCommand
            }

            KeyboardView {
                anchors {
                    top: statusBar.bottom
                    left: parent.left
                    right: parent.right
                    bottom: parent.bottom
                    margins: units.gu(0.5)
                }
                visible: sections.selectedIndex === 0
                backend: backend
            }

            TextView {
                anchors {
                    top: statusBar.bottom
                    left: parent.left
                    right: parent.right
                    bottom: parent.bottom
                }
                visible: sections.selectedIndex === 1
                backend: backend
            }
        }
    }
}
