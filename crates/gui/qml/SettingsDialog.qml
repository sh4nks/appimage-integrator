import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts

Dialog {
    id: dialog

    property string appimageDir: ""
    property var extraAppimageDirs: []
    property var watchDirs: []
    property var services: ({})
    property alias watchService: watchServiceBox.checked
    property alias updateTimer: updateTimerBox.checked

    function edit(settings, installedServices) {
        appimageDir = settings.appimageDir
        extraAppimageDirs = settings.extraAppimageDirs
        watchDirs = settings.watchDirs
        services = installedServices
        watchService = services.watchService === true
        updateTimer = services.updateTimer === true
        open()
    }

    function isListed(dir) {
        return dir === appimageDir || extraAppimageDirs.includes(dir) || watchDirs.includes(dir)
    }

    function chooseAppimageDir(dir) {
        removeDir(dir)
        appimageDir = dir
    }

    function addExtraAppimageDir(dir) {
        if (!isListed(dir))
            extraAppimageDirs = extraAppimageDirs.concat([dir])
    }

    function addWatchDir(dir) {
        if (!isListed(dir))
            watchDirs = watchDirs.concat([dir])
    }

    function removeDir(dir) {
        extraAppimageDirs = extraAppimageDirs.filter(listed => listed !== dir)
        watchDirs = watchDirs.filter(listed => listed !== dir)
    }

    component DirRow: RowLayout {
        id: dirRow

        required property string modelData

        Layout.fillWidth: true
        spacing: 8

        Label {
            Layout.fillWidth: true
            text: dirRow.modelData
            elide: Text.ElideMiddle
        }
        Button {
            text: "Remove"
            icon.name: "list-remove"
            onClicked: dialog.removeDir(dirRow.modelData)
        }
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
        ScrollBar.vertical: ScrollBar {
            id: scrollBar
        }

        ColumnLayout {
            id: column

            width: content.width - (scrollBar.visible ? scrollBar.width + 6 : 0)
            spacing: 6

            Label {
                text: "Applications folder"
                font.bold: true
            }
            Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                opacity: 0.7
                text: "Integrating an AppImage moves it here."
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
                    onClicked: folderDialog.choose("appimageDir")
                }
            }

            Label {
                Layout.topMargin: 12
                text: "Other application folders"
                font.bold: true
            }
            Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                opacity: 0.7
                text: "AppImages in these folders are integrated where they are."
            }
            Repeater {
                model: dialog.extraAppimageDirs

                DirRow {}
            }
            Label {
                visible: dialog.extraAppimageDirs.length === 0
                opacity: 0.7
                text: "No other application folder."
            }
            Button {
                text: "Add folder..."
                icon.name: "list-add"
                onClicked: folderDialog.choose("extraAppimageDir")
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
                text: "AppImages dropped into these folders are moved to the applications folder and integrated."
            }
            Repeater {
                model: dialog.watchDirs

                DirRow {}
            }
            Label {
                visible: dialog.watchDirs.length === 0
                opacity: 0.7
                text: "No folder is watched."
            }
            Button {
                text: "Add folder..."
                icon.name: "list-add"
                onClicked: folderDialog.choose("watchDir")
            }

            Label {
                Layout.topMargin: 12
                text: "Background services"
                font.bold: true
            }
            CheckBox {
                id: watchServiceBox

                text: "Integrate AppImages in these folders automatically"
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

        property string purpose: ""

        function choose(dirPurpose) {
            purpose = dirPurpose
            currentFolder = "file://" + dialog.appimageDir.split("/").map(encodeURIComponent).join("/")
            open()
        }

        title: ({
            appimageDir: "Choose the applications folder",
            extraAppimageDir: "Add an application folder",
            watchDir: "Add a watched folder"
        })[purpose] ?? ""
        onAccepted: {
            const path = decodeURIComponent(selectedFolder.toString().replace(/^file:\/\//, ""))
            const dir = path.replace(/(.)\/+$/, "$1")
            if (purpose === "extraAppimageDir")
                dialog.addExtraAppimageDir(dir)
            else if (purpose === "watchDir")
                dialog.addWatchDir(dir)
            else
                dialog.chooseAppimageDir(dir)
        }
    }
}
