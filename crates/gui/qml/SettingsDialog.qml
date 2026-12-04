import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts

Dialog {
    id: dialog

    property string appimageDir: ""
    property var watchDirs: []
    property var services: ({})
    property alias watchService: watchServiceBox.checked
    property alias updateTimer: updateTimerBox.checked

    function edit(settings, installedServices) {
        appimageDir = settings.appimageDir
        watchDirs = settings.watchDirs
        services = installedServices
        watchService = services.watchService === true
        updateTimer = services.updateTimer === true
        open()
    }

    function chooseAppimageDir(dir) {
        if (watchDirs.length === 1 && watchDirs[0] === appimageDir)
            watchDirs = [dir]
        appimageDir = dir
    }

    function addWatchDir(dir) {
        if (!watchDirs.includes(dir))
            watchDirs = watchDirs.concat([dir])
    }

    function removeWatchDir(dir) {
        watchDirs = watchDirs.filter(watched => watched !== dir)
    }

    anchors.centerIn: parent
    width: Math.min(parent.width - 40, 560)
    height: Math.min(implicitHeight, parent.height - 20)
    modal: true
    title: "Settings"
    standardButtons: Dialog.Save | Dialog.Cancel

    contentItem: Flickable {
        id: content

        implicitHeight: column.implicitHeight
        contentHeight: column.implicitHeight
        clip: true
        ScrollBar.vertical: ScrollBar {}

        ColumnLayout {
            id: column

            width: content.width
            spacing: 6

            Label {
                text: "Applications folder"
                font.bold: true
            }
            Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                opacity: 0.7
                text: "Integrating an AppImage moves it into this folder."
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: 8

                Label {
                    Layout.fillWidth: true
                    text: dialog.appimageDir
                    elide: Text.ElideMiddle
                }
                Button {
                    text: "Choose..."
                    icon.name: "document-open-folder"
                    onClicked: folderDialog.choose(false)
                }
            }

            Label {
                Layout.topMargin: 12
                text: "Watched folders"
                font.bold: true
            }
            Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                opacity: 0.7
                text: "AppImages in these folders are integrated where they are, by the sync command and the background service."
            }
            Repeater {
                model: dialog.watchDirs

                RowLayout {
                    id: watchRow

                    required property string modelData

                    Layout.fillWidth: true
                    spacing: 8

                    Label {
                        Layout.fillWidth: true
                        text: watchRow.modelData
                        elide: Text.ElideMiddle
                    }
                    Button {
                        text: "Remove"
                        icon.name: "list-remove"
                        onClicked: dialog.removeWatchDir(watchRow.modelData)
                    }
                }
            }
            Label {
                visible: dialog.watchDirs.length === 0
                opacity: 0.7
                text: "No folder is watched."
            }
            Button {
                text: "Add folder..."
                icon.name: "list-add"
                onClicked: folderDialog.choose(true)
            }

            Label {
                Layout.topMargin: 12
                text: "Background services"
                font.bold: true
            }
            CheckBox {
                id: watchServiceBox

                text: "Integrate AppImages in the watched folders automatically"
                enabled: dialog.services.watchService !== null
            }
            CheckBox {
                id: updateTimerBox

                text: "Check for updates once a day and notify"
                enabled: dialog.services.updateTimer !== null
            }
            Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                opacity: 0.7
                visible: !watchServiceBox.enabled || !updateTimerBox.enabled
                text: "A greyed out service has no systemd user unit that can be switched on or off."
            }
        }
    }

    FolderDialog {
        id: folderDialog

        property bool addsWatchDir: false

        function choose(forWatchDir) {
            addsWatchDir = forWatchDir
            currentFolder = "file://" + dialog.appimageDir.split("/").map(encodeURIComponent).join("/")
            open()
        }

        title: addsWatchDir ? "Add a watched folder" : "Choose the applications folder"
        onAccepted: {
            const path = decodeURIComponent(selectedFolder.toString().replace(/^file:\/\//, ""))
            const dir = path.replace(/(.)\/+$/, "$1")
            if (addsWatchDir)
                dialog.addWatchDir(dir)
            else
                dialog.chooseAppimageDir(dir)
        }
    }
}
