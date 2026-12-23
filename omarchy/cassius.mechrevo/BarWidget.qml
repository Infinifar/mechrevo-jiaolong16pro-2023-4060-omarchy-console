import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Commons as Commons
import qs.Ui
import "Model.js" as Model

BarWidget {
  id: root
  moduleName: "cassius.mechrevo"
  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  readonly property string helperPath: "/usr/libexec/mechrevo-panel-helper"
  readonly property var profileOptions: [
    { key: "quiet" },
    { key: "balanced" },
    { key: "performance" }
  ]

  property bool popupOpen: false
  property bool loading: false
  property bool _refreshAgain: false
  property string errorCode: ""
  property string pendingAction: ""
  property string actionError: ""
  property string actionNotice: ""
  property string pendingProfileTarget: ""
  property string profileFailure: ""
  property bool _verifyProfile: false
  property bool _verifyAgain: false
  property var snapshot: ({
    allowed: false,
    profile: "",
    profileChoices: [],
    brightness: null,
    maxBrightness: null,
    keyboardMode: "",
    keyboardModes: ["cyclic", "fixed"],
    issues: []
  })

  readonly property var modeOptions: root.snapshot.keyboardModes && root.snapshot.keyboardModes.length > 0
    ? root.snapshot.keyboardModes
    : ["cyclic", "fixed"]

  Translations {
    id: strings
    directory: Qt.resolvedUrl("i18n")
  }

  readonly property string profileLabel: Model.profileLabel(root.snapshot.profile, strings)
  readonly property string activeProfileKey: Model.profileKey(root.snapshot.profile)

  function close() {
    popupOpen = false
  }

  function refresh(verifyProfile) {
    if (statusProcess.running) {
      _refreshAgain = true
      if (verifyProfile === true) _verifyAgain = true
      return
    }
    _verifyProfile = verifyProfile === true
    loading = true
    statusProcess.running = true
  }

  function applyStatus(raw) {
    var parsed = Model.parseStatus(raw)
    if (!parsed.ok) {
      errorCode = parsed.code
      return
    }
    errorCode = ""
    snapshot = parsed
    if (_verifyProfile) {
      _verifyProfile = false
      var target = pendingProfileTarget
      pendingProfileTarget = ""
      pendingAction = ""
      if (target !== "" && (snapshot.profile === target
          || (target === "performance" && snapshot.profile === "balanced-performance"))) {
        actionNotice = profileFailure !== "" ? strings.t("warning.profile") : ""
        actionError = ""
      } else {
        actionError = profileFailure !== "" ? profileFailure : strings.t("error.profile")
      }
      profileFailure = ""
    }
  }

  function tooltip() {
    if (errorCode !== "") return strings.t("error." + errorCode)
    if (!snapshot.profile) return strings.t("tooltip.reading")
    return strings.t("tooltip")
      .arg(Model.profileLabel(snapshot.profile, strings))
      .arg(Model.brightnessLabel(snapshot.brightness, snapshot.maxBrightness, strings))
  }

  function helperErrorText(code) {
    switch (code) {
      case "dmi_mismatch": return strings.t("error.dmi")
      case "permission_denied": return strings.t("error.permission")
      case "driver_missing":
      case "device_missing": return strings.t("error.device")
      case "invalid_value": return strings.t("error.invalid")
      case "readback_mismatch": return strings.t("error.readback")
      case "read_failed": return strings.t("error.read")
      default: return strings.t("error.generic")
    }
  }

  function selectProfile(key) {
    if (pendingAction !== "") return
    var ppd = Model.ppdProfile(key)
    if (ppd === "") return
    actionError = ""
    actionNotice = ""
    pendingAction = "profile"
    pendingProfileTarget = Model.sysfsProfile(key)
    profileFailure = ""
    _verifyProfile = false
    _verifyAgain = false
    profileProcess.command = ["omarchy-powerprofiles-set", "autodetect", ppd]
    profileProcess.running = true
  }

  function changeBrightness(delta) {
    if (pendingAction !== "") return
    if (snapshot.brightness === null || snapshot.maxBrightness === null) return
    var target = Math.max(0, Math.min(snapshot.maxBrightness, snapshot.brightness + delta))
    if (target === snapshot.brightness) return
    actionError = ""
    actionNotice = ""
    pendingAction = "brightness"
    writeProcess.command = ["pkexec", helperPath, "brightness", String(target)]
    writeProcess.running = true
  }

  function selectMode(mode) {
    if (pendingAction !== "") return
    if (snapshot.keyboardMode === mode) return
    actionError = ""
    actionNotice = ""
    pendingAction = "keyboard_mode"
    writeProcess.command = ["pkexec", helperPath, "keyboard-mode", mode]
    writeProcess.running = true
  }

  Component.onCompleted: refresh()

  Process {
    id: statusProcess
    command: [root.helperPath, "status"]
    stdout: StdioCollector {
      id: statusStdout
      waitForEnd: true
    }
    stderr: StdioCollector {
      id: statusStderr
      waitForEnd: true
    }
    onExited: function(exitCode) {
      root.loading = false
      if (exitCode === 0) {
        root.applyStatus(statusStdout.text)
      } else {
        root.errorCode = "helper"
        if (root._verifyProfile) {
          root._verifyProfile = false
          root.pendingAction = ""
          root.actionError = strings.t("error.helper")
        }
      }
      if (root._refreshAgain) {
        root._refreshAgain = false
        var verify = root._verifyAgain
        root._verifyAgain = false
        root.refresh(verify)
      }
    }
  }

  Process {
    id: profileProcess
    stdout: StdioCollector {
      id: profileStdout
      waitForEnd: true
    }
    stderr: StdioCollector {
      id: profileStderr
      waitForEnd: true
    }
    onExited: function(exitCode) {
      if (exitCode !== 0) {
        var message = Model.lastLine(profileStderr.text)
        root.profileFailure = message !== "" ? message.slice(0, 160) : strings.t("error.profile")
      }
      // The driver can apply a profile and still return ENOMSG. Read the
      // actual sysfs value before deciding whether the action failed.
      root._verifyAgain = true
      root.refresh(true)
    }
  }

  Process {
    id: writeProcess
    stdout: StdioCollector {
      id: writeStdout
      waitForEnd: true
    }
    stderr: StdioCollector {
      id: writeStderr
      waitForEnd: true
    }
    onExited: function(exitCode) {
      root.pendingAction = ""
      var result = Model.parseHelperResult(writeStdout.text)
      if (exitCode !== 0 || !result.ok) {
        var detail = Model.lastLine(writeStderr.text)
        root.actionError = !result.ok
          ? root.helperErrorText(result.code)
          : (detail !== "" ? detail.slice(0, 160) : strings.t("error.write"))
      } else if (result.warning !== "") {
        root.actionNotice = strings.t("warning.applied")
      }
      root.refresh()
    }
  }

  WidgetButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    text: root.errorCode === "" ? Model.profileIcon(root.snapshot.profile) : "󰅚"
    tooltipText: root.tooltip()
    onPressed: function(mouseButton) {
      root.popupOpen = !root.popupOpen
      if (root.popupOpen) root.refresh()
    }
  }

  PopupCard {
    id: popup
    anchorItem: root
    bar: root.bar
    owner: root
    open: root.popupOpen
    contentWidth: popup.fittedContentWidth(Style.space(320))
    contentHeight: popup.fittedContentHeight(content.implicitHeight)

    Column {
      id: content
      width: parent.width
      spacing: Style.space(8)

      Text {
        textFormat: Text.PlainText
        text: strings.t("title")
        color: Commons.Color.popups.text
        font.family: Style.font.family
        font.pixelSize: Style.font.subtitle
        font.bold: true
      }

      Row {
        id: profileRow
        width: parent.width
        spacing: Style.space(6)

        readonly property real cellWidth: root.profileOptions.length > 0
          ? (width - spacing * (root.profileOptions.length - 1)) / root.profileOptions.length
          : 0

        Repeater {
          model: root.profileOptions
          Button {
            required property var modelData
            width: profileRow.cellWidth
            iconText: Model.profileIconKey(modelData.key)
            iconSize: Style.font.title
            text: strings.t("profile." + modelData.key)
            fontSize: Style.font.bodySmall
            foreground: Commons.Color.popups.text
            fontFamily: Style.font.family
            horizontalPadding: Style.spacing.controlPaddingX
            verticalPadding: Style.spacing.controlPaddingY + Style.space(2)
            bordered: true
            active: root.activeProfileKey === modelData.key
            opacity: root.pendingAction === "" ? 1 : 0.45
            onClicked: root.selectProfile(modelData.key)
          }
        }
      }

      Row {
        width: parent.width
        spacing: Style.space(8)

        Text {
          textFormat: Text.PlainText
          text: strings.t("brightness.label")
          color: Commons.Color.popups.text
          font.family: Style.font.family
          font.pixelSize: Style.font.body
          opacity: 0.7
          width: Style.space(112)
        }

        Button {
          width: Style.space(36)
          text: "−"
          foreground: Commons.Color.popups.text
          fontFamily: Style.font.family
          fontSize: Style.font.body
          horizontalPadding: 0
          verticalPadding: Style.spacing.controlPaddingY
          bordered: true
          opacity: root.pendingAction === "" ? 1 : 0.45
          onClicked: root.changeBrightness(-1)
        }

        Text {
          textFormat: Text.PlainText
          text: Model.brightnessLabel(root.snapshot.brightness, root.snapshot.maxBrightness, strings)
          color: Commons.Color.popups.text
          font.family: Style.font.family
          font.pixelSize: Style.font.body
          width: Style.space(52)
          horizontalAlignment: Text.AlignHCenter
          anchors.verticalCenter: parent.verticalCenter
        }

        Button {
          width: Style.space(36)
          text: "+"
          foreground: Commons.Color.popups.text
          fontFamily: Style.font.family
          fontSize: Style.font.body
          horizontalPadding: 0
          verticalPadding: Style.spacing.controlPaddingY
          bordered: true
          opacity: root.pendingAction === "" ? 1 : 0.45
          onClicked: root.changeBrightness(1)
        }
      }

      Text {
        textFormat: Text.PlainText
        text: strings.t("mode.label")
        color: Commons.Color.popups.text
        opacity: 0.7
        font.family: Style.font.family
        font.pixelSize: Style.font.body
      }

      Row {
        id: modeRow
        width: parent.width
        spacing: Style.space(6)

        readonly property real cellWidth: root.modeOptions.length > 0
          ? (width - spacing * (root.modeOptions.length - 1)) / root.modeOptions.length
          : 0

        Repeater {
          model: root.modeOptions
          Button {
            required property var modelData
            width: modeRow.cellWidth
            text: Model.modeLabel(modelData, strings)
            fontSize: Style.font.bodySmall
            foreground: Commons.Color.popups.text
            fontFamily: Style.font.family
            horizontalPadding: Style.spacing.controlPaddingX
            verticalPadding: Style.spacing.controlPaddingY + Style.space(2)
            bordered: true
            active: root.snapshot.keyboardMode === modelData
            opacity: root.pendingAction === "" ? 1 : 0.45
            onClicked: root.selectMode(modelData)
          }
        }
      }

      Text {
        textFormat: Text.PlainText
        text: strings.t("mode.note")
        color: Commons.Color.popups.text
        opacity: 0.55
        font.family: Style.font.family
        font.pixelSize: Style.font.bodySmall
        wrapMode: Text.Wrap
        width: parent.width
      }

      Text {
        visible: root.pendingAction !== ""
        textFormat: Text.PlainText
        text: strings.t("state.applying")
        color: Commons.Color.popups.text
        opacity: 0.7
        font.family: Style.font.family
        font.pixelSize: Style.font.bodySmall
      }

      Text {
        visible: root.actionError !== "" || root.actionNotice !== ""
        textFormat: Text.PlainText
        text: root.actionError !== "" ? root.actionError : root.actionNotice
        color: Commons.Color.popups.text
        opacity: 0.8
        font.family: Style.font.family
        font.pixelSize: Style.font.bodySmall
        wrapMode: Text.Wrap
        width: parent.width
      }

      Text {
        visible: root.errorCode !== "" || !root.snapshot.allowed
        textFormat: Text.PlainText
        text: root.errorCode !== ""
          ? strings.t("error." + root.errorCode)
          : strings.t("error.unsupported")
        color: Commons.Color.popups.text
        opacity: 0.7
        font.family: Style.font.family
        font.pixelSize: Style.font.bodySmall
        wrapMode: Text.Wrap
        width: parent.width
      }
    }
  }
}
