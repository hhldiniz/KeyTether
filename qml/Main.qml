import QtQuick 2.12
import QtQuick.Window 2.2
import Qt.labs.settings 1.0
import Lomiri.Components 1.3
import Lomiri.Components.Popups 1.3

import KeyTether 1.0
import "layout.js" as Layout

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

        Settings {
            id: settings

            // Id of the computer's keyboard layout (layout.js).
            property string keyboardLayout: Layout.defaultLayout(Qt.locale().name)
        }

        KeyboardBackend {
            id: backend

            layout: settings.keyboardLayout
            Component.onCompleted: refresh()
        }

        Component {
            id: layoutDialog

            Dialog {
                id: dialog

                title: i18n.tr("Computer keyboard layout")
                text: i18n.tr("Choose the keyboard layout set on the computer. The keys and the text are sent for it.")

                Repeater {
                    model: Layout.layouts

                    Button {
                        text: modelData.name
                        color: modelData.id === backend.layout
                            ? theme.palette.normal.positive
                            : theme.palette.normal.base
                        onClicked: {
                            settings.keyboardLayout = modelData.id
                            PopupUtils.close(dialog)
                        }
                    }
                }

                Button {
                    text: i18n.tr("Cancel")
                    onClicked: PopupUtils.close(dialog)
                }
            }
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

                trailingActionBar.actions: [
                    Action {
                        iconName: "input-keyboard-symbolic"
                        text: i18n.tr("Keyboard layout")
                        onTriggered: PopupUtils.open(layoutDialog)
                    }
                ]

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
