#!/bin/sh
# Runs the QML tests in tests/qml. They need Qt 5 with QtTest and Lomiri UI
# Toolkit, as in Clickable's Ubuntu Touch image:
#
#   clickable run --arch amd64 tests/qml/run.sh
#
# Extra arguments go to qmltestrunner, for example a test function:
#
#   clickable run --arch amd64 tests/qml/run.sh MouseView::test_tapClicksLeft
set -eu

cd "$(dirname "$0")/../.."

# MouseView keeps its settings with Qt.labs.settings: use an empty
# configuration directory, so earlier runs do not change the results.
config=$(mktemp -d)
trap 'rm -rf "$config"' EXIT

# Qt Quick needs OpenGL, which the offscreen platform lacks: run on a
# virtual X display, with Mesa's software rendering.
XDG_CONFIG_HOME=$config QT_QPA_PLATFORM=xcb QT_SELECT=qt5 \
    xvfb-run -a -s "-screen 0 1024x768x24" qmltestrunner -input tests/qml "$@"
