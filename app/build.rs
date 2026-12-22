use cxx_qt_build::{CxxQtBuilder, QmlModule};

const QML: &[&str] = &[
    "Main", "Sidebar", "HomePage", "ToolGrid", "ToolCard", "ToolPage", "OptionRow", "ReviewDialog",
    "ProfilesPage", "HistoryPage", "SettingsPage", "FontField", "KeysField", "ChoiceField",
    "WindowPreview", "PanelPreview", "ColorsPreview", "FontsPreview", "PromptPreview", "Page",
];

fn main() {
    let files: Vec<String> = QML.iter().map(|f| format!("qml/{f}.qml")).collect();
    let module = QmlModule::new("io.github.yeeboein.sulfur").qml_files(&files);
    let builder = CxxQtBuilder::new_qml_module(module)
        .qt_module("Widgets")
        .qt_module("QuickControls2")
        .files(["src/backend.rs"])
        .cpp_file("cpp/shell.cpp");
    // SAFETY: only adds include folders for KDE's colour scheme library.
    unsafe {
        builder.cc_builder(|cc| {
            for lib in ["KColorScheme", "KConfig", "KConfigCore", "KGuiAddons"] {
                cc.include(format!("/usr/include/KF6/{lib}"));
            }
        })
    }
    .build();
    println!("cargo:rustc-link-lib=KF6ColorScheme");
    println!("cargo:rerun-if-changed=qml");
}
