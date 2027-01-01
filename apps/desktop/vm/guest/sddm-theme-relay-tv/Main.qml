/*
 * Relay TV login screen (SDDM theme).
 *
 * This is a port of the lock screen the GPUI shell draws (apps/desktop/gpui/src/main.rs,
 * lock_screen): the shell locks with its own overlay while SDDM only appears when
 * there is no session, and the two are meant to look identical. Same design grid
 * as the shell: 1440 design px tall on a big display, 900 in compact mode
 * (viewport width < 1920), scale = height / designHeight, and every size below
 * is multiplied by u().
 *
 * Differences are only what a greeter must have: the shell's "LOCKED" power
 * menu entry becomes CANCEL here, and the password goes through sddm.login()
 * (the sdmd PAM stack) instead of the tvui-lock-auth helper.
 */
import QtQuick

Item {
    id: root
    width: 1920
    height: 1080

    readonly property bool compact: width < 1920
    readonly property real designHeight: compact ? 900 : 1440
    readonly property real scale: height / designHeight
    readonly property real designWidth: width / scale
    readonly property real contentWidth: designWidth - 2 * 76
    function u(v) { return v * scale }

    readonly property color white: "#f5f3ed"
    readonly property color muted: "#d3d1cb"
    readonly property color red: "#f04b3e"

    readonly property string userName: (userModel && userModel.lastUser && userModel.lastUser.length > 0)
                                        ? userModel.lastUser : "user"
    readonly property int sessionIndex: (sessionModel && sessionModel.lastIndex >= 0) ? sessionModel.lastIndex : 0

    property string clock: ""
    property string dateLabel: ""
    property bool shift: false
    property bool symbols: false
    property bool checking: false
    property bool statusError: false
    property string status: "TYPE YOUR PASSWORD — OR USE THE D-PAD"
    property string powerMenu: ""      // "" | "menu" | "reboot" | "poweroff"

    FontLoader { id: doto; source: "Doto-Bold.ttf" }

    function refreshClock() {
        var d = new Date();
        var hh = ("0" + d.getHours()).slice(-2);
        var mm = ("0" + d.getMinutes()).slice(-2);
        clock = hh + ":" + mm;
        var weekdays = ["SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY"];
        var months = ["JANUARY", "FEBRUARY", "MARCH", "APRIL", "MAY", "JUNE", "JULY",
                      "AUGUST", "SEPTEMBER", "OCTOBER", "NOVEMBER", "DECEMBER"];
        dateLabel = weekdays[d.getDay()] + ", " + months[d.getMonth()] + " " + d.getDate() + " " + d.getFullYear();
    }
    Timer { interval: 500; running: true; repeat: true; onTriggered: root.refreshClock() }
    Component.onCompleted: { refreshClock(); passwordField.forceActiveFocus(); }

    function submit() {
        if (checking || passwordField.text.length === 0) {
            return;
        }
        checking = true;
        statusError = false;
        status = "VERIFYING…";
        sddm.login(userName, passwordField.text, sessionIndex);
    }

    function typeChar(ch) {
        if (checking) {
            return;
        }
        passwordField.text += ch;
        passwordField.cursorPosition = passwordField.text.length;
        statusError = false;
        status = "TYPE YOUR PASSWORD — OR USE THE D-PAD";
    }

    function pressKey(kind, ch) {
        if (checking) {
            return;
        }
        switch (kind) {
        case "char": typeChar(ch); break;
        case "space": typeChar(" "); break;
        case "shift": shift = !shift; break;
        case "symbols": symbols = !symbols; break;
        case "backspace":
            passwordField.text = passwordField.text.slice(0, -1);
            passwordField.cursorPosition = passwordField.text.length;
            break;
        case "clear":
            passwordField.text = "";
            statusError = false;
            status = "TYPE YOUR PASSWORD — OR USE THE D-PAD";
            break;
        case "submit": submit(); break;
        case "power": powerMenu = powerMenu === "" ? "menu" : ""; break;
        }
        passwordField.forceActiveFocus();
    }

    function powerItems() {
        switch (powerMenu) {
        case "": return [];
        case "menu": return [
            { kind: "reboot", label: "RESTART", danger: true },
            { kind: "poweroff", label: "POWER OFF", danger: true },
            { kind: "cancel", label: "CANCEL", danger: false }
        ];
        case "reboot": return [
            { kind: "cancel", label: "CANCEL", danger: false },
            { kind: "reboot-now", label: "RESTART NOW", danger: true }
        ];
        default: return [
            { kind: "cancel", label: "CANCEL", danger: false },
            { kind: "poweroff-now", label: "POWER OFF NOW", danger: true }
        ];
        }
    }

    function powerTitle() {
        switch (powerMenu) {
        case "reboot": return "RESTART THE TV?";
        case "poweroff": return "TURN THE TV OFF?";
        default: return "POWER";
        }
    }

    function powerActivate(kind) {
        switch (kind) {
        case "cancel": powerMenu = ""; break;
        case "reboot": powerMenu = "reboot"; break;
        case "poweroff": powerMenu = "poweroff"; break;
        case "reboot-now": if (sddm.canReboot) { sddm.reboot(); } break;
        case "poweroff-now": if (sddm.canPowerOff) { sddm.powerOff(); } break;
        }
        passwordField.forceActiveFocus();
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            root.checking = false;
            root.statusError = true;
            root.status = "WRONG PASSWORD — TRY AGAIN";
            passwordField.text = "";
            passwordField.forceActiveFocus();
        }
        function onLoginSucceeded() {
            root.checking = false;
        }
    }

    Keys.onEscapePressed: {
        if (powerMenu !== "") {
            powerMenu = "";
        } else {
            passwordField.text = "";
            statusError = false;
            status = "TYPE YOUR PASSWORD — OR USE THE D-PAD";
        }
    }

    Image {
        anchors.fill: parent
        source: "mosaic.png"
        fillMode: Image.PreserveAspectCrop
        opacity: 0.24
    }
    Rectangle { anchors.fill: parent; color: "#ea06070a" }

    // ------------------------------------------------------------------ keyboard grid
    readonly property real keyW: Math.max(38, Math.min(52, contentWidth / 26.0))
    readonly property real keyH: keyW * 0.88
    readonly property real keyGap: keyW * 0.2

    function keyRows() {
        var letterRows = symbols ? [
            ["!", "@", "#", "$", "%", "^", "&", "*", "(", ")"],
            ["-", "+", "=", "[", "]", "{", "}", ":", ";"],
            ["'", "\"", ",", ".", "<", ">", "/", "?", "\\", "|"],
            ["_", "`", "~"]
        ] : [
            ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
            ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"],
            ["a", "s", "d", "f", "g", "h", "j", "k", "l"],
            ["z", "x", "c", "v", "b", "n", "m", "-", "_"]
        ];
        var rows = [];
        var staggers = [0, 0.35, 0.7, 1.0];
        for (var r = 0; r < letterRows.length; r++) {
            var keys = [];
            for (var c = 0; c < letterRows[r].length; c++) {
                var ch = letterRows[r][c];
                var shown = (shift && !symbols && ch.length === 1 && /[a-z]/.test(ch)) ? ch.toUpperCase() : ch;
                keys.push({ kind: "char", label: shown, value: (shift && !symbols && ch.length === 1 && /[a-z]/.test(ch)) ? ch.toUpperCase() : ch, wf: 1.0, wide: false });
            }
            rows.push({ stagger: staggers[r] || 0, keys: keys });
        }
        rows.push({ stagger: 0, keys: [
            { kind: "shift", label: shift ? "SHIFT ON" : "SHIFT", wf: 1.5, wide: true },
            { kind: "symbols", label: symbols ? "ABC" : "SYMBOLS", wf: 1.5, wide: true },
            { kind: "space", label: "SPACE", wf: 1.9, wide: true },
            { kind: "backspace", label: "BACKSPACE", wf: 1.7, wide: true },
            { kind: "clear", label: "CLEAR", wf: 1.2, wide: true },
            { kind: "submit", label: "UNLOCK", wf: 1.5, wide: true, accent: true },
            { kind: "power", label: "POWER", wf: 1.4, wide: true }
        ] });
        return rows;
    }

    /// Pixel width of the widest keyboard row. A QML Column left-aligns its children, so
    /// every line is given this width and centred inside it, matching the shell's flex
    /// column (which centres each child).
    readonly property real rowWidth: {
        var rows = keyRows();
        var widest = 0;
        for (var i = 0; i < rows.length; i++) {
            var row = rows[i];
            var units = row.stagger;
            for (var k = 0; k < row.keys.length; k++) {
                units += row.keys[k].wf;
            }
            // Row puts one gap between every pair of children, and the stagger spacer counts.
            units += (row.stagger > 0 ? row.keys.length : row.keys.length - 1) * 0.2;
            if (units > widest) {
                widest = units;
            }
        }
        return u(keyW * widest);
    }

    Column {
        id: contentCol
        anchors.centerIn: parent
        width: root.rowWidth
        spacing: root.u(12)

        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: root.clock
            font.family: doto.name
            font.weight: Font.Black
            font.pixelSize: root.u(104)
            lineHeight: root.u(130)
            lineHeightMode: Text.FixedHeight
            color: root.white
        }
        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: root.dateLabel
            font.pixelSize: root.u(18)
            color: root.muted
        }
        Item {
            width: parent.width
            height: pillRow.implicitHeight
            Row {
                id: pillRow
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: root.u(10)
                Rectangle {
                    width: pill.implicitWidth + root.u(16)
                    height: pill.implicitHeight + root.u(6)
                    radius: height / 2
                    color: root.red
                    Text {
                        id: pill
                        anchors.centerIn: parent
                        text: "LOCKED"
                        font.pixelSize: root.u(12)
                        color: root.white
                    }
                }
                Text {
                    text: root.userName
                    font.pixelSize: root.u(20)
                    color: root.white
                    anchors.verticalCenter: parent.verticalCenter
                }
            }
        }

        Item {
            width: parent.width
            height: root.u(70)
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                y: root.u(6)
                width: root.u(520)
                height: root.u(64)
                radius: root.u(16)
                color: "#e00b0c0d"
                border.width: 1
                border.color: root.checking ? root.muted
                                            : Qt.rgba(0xf5 / 255, 0xf3 / 255, 0xed / 255, 0.28)
                Text {
                    anchors.centerIn: parent
                    visible: passwordField.text.length === 0
                    text: "PASSWORD"
                    font.pixelSize: root.u(17)
                    color: root.muted
                }
                TextInput {
                    id: passwordField
                    anchors.fill: parent
                    anchors.leftMargin: root.u(24)
                    anchors.rightMargin: root.u(24)
                    focus: true
                    horizontalAlignment: TextInput.AlignHCenter
                    verticalAlignment: TextInput.AlignVCenter
                    echoMode: TextInput.Password
                    passwordCharacter: "●"
                    font.family: doto.name
                    font.pixelSize: root.u(26)
                    color: root.white
                    selectByMouse: true
                    onAccepted: root.submit()
                    onTextEdited: {
                        if (root.statusError) {
                            root.statusError = false;
                            root.status = "TYPE YOUR PASSWORD — OR USE THE D-PAD";
                        }
                    }
                }
            }
        }

        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: root.status
            font.pixelSize: root.u(17)
            color: root.statusError ? root.red : root.muted
        }

        Column {
            width: parent.width
            spacing: root.u(root.keyGap)
            Repeater {
                model: root.keyRows()
                delegate: Item {
                    width: root.rowWidth
                    height: root.u(root.keyH)
                    Row {
                        anchors.horizontalCenter: parent.horizontalCenter
                        spacing: root.u(root.keyGap)
                        Item {
                            width: root.u(root.keyW * modelData.stagger)
                            height: 1
                        }
                        Repeater {
                            model: modelData.keys
                            delegate: Rectangle {
                                readonly property bool hovered: mouse.containsMouse
                                readonly property color baseColor: modelData.accent
                                    ? (hovered ? root.red : "#24f04b3e")
                                    : (hovered ? "#26f5f3ed" : "#99101112")
                                readonly property color textColor: modelData.accent && hovered
                                    ? "#111213" : (hovered ? root.white : "#d3d1cb")
                                width: root.u(root.keyW * modelData.wf)
                                height: root.u(root.keyH)
                                radius: root.u(root.keyH * 0.28)
                                color: baseColor
                                border.width: 1
                                border.color: modelData.accent
                                    ? root.red
                                    : (hovered ? root.white
                                               : Qt.rgba(0xf5 / 255, 0xf3 / 255, 0xed / 255, 0.12))
                                Text {
                                    anchors.centerIn: parent
                                    text: modelData.label
                                    font.pixelSize: root.u(modelData.wide
                                                           ? root.keyW * 0.26
                                                           : root.keyW * 0.44)
                                    color: textColor
                                }
                                MouseArea {
                                    id: mouse
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    onClicked: root.pressKey(modelData.kind, modelData.value)
                                }
                            }
                        }
                    }
                }
            }
        }

        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: "A TYPE · B DELETE · LB SHIFT · RB SYMBOLS · ENTER UNLOCK"
            font.pixelSize: root.u(13)
            color: root.muted
        }
    }

    // ------------------------------------------------------------------ power menu
    Rectangle {
        anchors.fill: parent
        visible: root.powerMenu !== ""
        color: "#e606070a"
        z: 10
        Column {
            anchors.centerIn: parent
            width: root.u(420)
            spacing: root.u(14)
            Text {
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                text: root.powerTitle()
                font.family: doto.name
                font.weight: Font.Black
                font.pixelSize: root.u(56)
                lineHeight: root.u(74)
                lineHeightMode: Text.FixedHeight
                color: root.white
            }
            Column {
                width: parent.width
                spacing: root.u(10)
                Repeater {
                    model: root.powerItems()
                    delegate: Rectangle {
                        readonly property bool hovered: itemMouse.containsMouse
                        readonly property bool danger: modelData.danger
                        width: root.u(420)
                        height: root.u(58)
                        radius: root.u(16)
                        color: danger ? (hovered ? root.red : "#1ff04b3e")
                                      : (hovered ? "#26f5f3ed" : "#99101112")
                        border.width: 1
                        border.color: hovered ? root.white
                                              : Qt.rgba(0xf5 / 255, 0xf3 / 255, 0xed / 255, 0.12)
                        Text {
                            anchors.centerIn: parent
                            text: modelData.label
                            font.pixelSize: root.u(20)
                            color: danger && hovered ? "#111213" : (hovered ? root.white : "#d3d1cb")
                        }
                        MouseArea {
                            id: itemMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            onClicked: root.powerActivate(modelData.kind)
                        }
                    }
                }
            }
            Text {
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                text: "D-PAD MOVE · A SELECT · B BACK"
                font.pixelSize: root.u(14)
                color: root.muted
            }
        }
    }
}
