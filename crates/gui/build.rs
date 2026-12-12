use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(
        QmlModule::new("AppImageIntegrator").qml_files(["qml/Main.qml", "qml/SettingsDialog.qml"]),
    )
    .files(["src/backend.rs"])
    .build();
}
