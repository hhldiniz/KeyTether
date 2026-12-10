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
        id: mainView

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

        MouseBackend {
            id: mouseBackend

            Component.onCompleted: refresh()
        }

        function releaseAll() {
            if (backend.connected)
                backend.releaseAll()
            if (mouseBackend.connected)
                mouseBackend.releaseAll()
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

        // Retry while the USB keyboard or mouse device is not available.
        Timer {
            interval: 2000
            repeat: true
            running: !backend.connected || !mouseBackend.connected
            onTriggered: {
                backend.refresh()
                mouseBackend.refresh()
            }
        }

        // Never leave keys or mouse buttons held down on the computer when
        // the app goes to the background.
        Connections {
            target: Qt.application
            onStateChanged: {
                if (Qt.application.state !== Qt.ApplicationActive)
                    mainView.releaseAll()
            }
        }

        Page {
            id: page

            // Indexes of the header sections.
            readonly property int keyboardSection: 0
            readonly property int functionKeysSection: 1
            readonly property int textSection: 2
            readonly property int mouseSection: 3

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
                    model: [i18n.tr("Keyboard"), i18n.tr("Function keys"), i18n.tr("Text"), i18n.tr("Mouse")]
                    onSelectedIndexChanged: mainView.releaseAll()
                }
            }

            StatusBar {
                id: statusBar

                readonly property var device: mouseSection ? mouseBackend : backend

                anchors {
                    top: header.bottom
                    left: parent.left
                    right: parent.right
                }
                mouseSection: sections.selectedIndex === page.mouseSection
                connected: device.connected
                devicePath: device.devicePath
                errorText: device.lastError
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
                visible: sections.selectedIndex === page.keyboardSection
                backend: backend
            }

            // Alternative keyboard with larger function, editing and
            // navigation keys.
            KeyboardView {
                anchors {
                    top: statusBar.bottom
                    left: parent.left
                    right: parent.right
                    bottom: parent.bottom
                    margins: units.gu(0.5)
                }
                visible: sections.selectedIndex === page.functionKeysSection
                backend: backend
                rows: Layout.functionKeyboard
                rowWidth: Layout.functionKeyboardWidth
            }

            TextView {
                anchors {
                    top: statusBar.bottom
                    left: parent.left
                    right: parent.right
                    bottom: parent.bottom
                }
                visible: sections.selectedIndex === page.textSection
                backend: backend
            }

            MouseView {
                anchors {
                    top: statusBar.bottom
                    left: parent.left
                    right: parent.right
                    bottom: parent.bottom
                }
                visible: sections.selectedIndex === page.mouseSection
                backend: mouseBackend
            }
        }
    }
}
