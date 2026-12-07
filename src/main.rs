mod backend;

use qmetaobject::prelude::*;
use qmetaobject::qrc;

qrc!(qml_resources,
    "/" {
        "qml/Main.qml",
        "qml/KeyboardView.qml",
        "qml/KeyButton.qml",
        "qml/TextView.qml",
        "qml/MouseView.qml",
        "qml/StatusBar.qml",
        "qml/layout.js",
    },
);

fn main() {
    qml_resources();
    qml_register_type::<backend::KeyboardBackend>(c"KeyTether", 1, 0, c"KeyboardBackend");
    qml_register_type::<backend::MouseBackend>(c"KeyTether", 1, 0, c"MouseBackend");

    let mut engine = QmlEngine::new();
    engine.load_file("qrc:/qml/Main.qml".into());
    engine.exec();
}
