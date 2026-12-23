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
  property bool popupOpen: false
  property bool loading: false
  property bool _refreshAgain: false
  property string errorCode: ""
  property var snapshot: ({
    allowed: false,
    profile: "",
    profile_choices: [],
    brightness: null,
    max_brightness: null,
    keyboard_mode: "",
    issues: []
  })

  Translations {
    id: strings
    directory: Qt.resolvedUrl("i18n")
  }

  readonly property string profileLabel: Model.profileLabel(root.snapshot.profile, strings)

  function close() {
    popupOpen = false
  }

  function refresh() {
    if (statusProcess.running) {
      _refreshAgain = true
      return
    }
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
  }

  function tooltip() {
    if (errorCode !== "") return strings.t("error." + errorCode)
    if (!snapshot.profile) return strings.t("tooltip.reading")
    return strings.t("tooltip")
      .arg(Model.profileLabel(snapshot.profile, strings))
      .arg(Model.brightnessLabel(snapshot.brightness, snapshot.maxBrightness, strings))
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
      if (exitCode === 0) root.applyStatus(statusStdout.text)
      else root.errorCode = "helper"
      if (root._refreshAgain) {
        root._refreshAgain = false
        root.refresh()
      }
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
    contentWidth: popup.fittedContentWidth(Style.space(300))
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
        spacing: Style.space(8)
        Text {
          textFormat: Text.PlainText
          text: strings.t("profile.label")
          color: Commons.Color.popups.text
          font.family: Style.font.family
          font.pixelSize: Style.font.body
          opacity: 0.7
          width: Style.space(112)
        }
        Text {
          textFormat: Text.PlainText
          text: root.loading ? strings.t("value.loading") : Model.profileLabel(root.snapshot.profile, strings)
          color: Commons.Color.popups.text
          font.family: Style.font.family
          font.pixelSize: Style.font.body
          font.bold: true
        }
      }

      Row {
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
        Text {
          textFormat: Text.PlainText
          text: Model.brightnessLabel(root.snapshot.brightness, root.snapshot.maxBrightness, strings)
          color: Commons.Color.popups.text
          font.family: Style.font.family
          font.pixelSize: Style.font.body
        }
      }

      Row {
        spacing: Style.space(8)
        Text {
          textFormat: Text.PlainText
          text: strings.t("mode.label")
          color: Commons.Color.popups.text
          font.family: Style.font.family
          font.pixelSize: Style.font.body
          opacity: 0.7
          width: Style.space(112)
        }
        Text {
          textFormat: Text.PlainText
          text: Model.modeLabel(root.snapshot.keyboard_mode, strings)
          color: Commons.Color.popups.text
          font.family: Style.font.family
          font.pixelSize: Style.font.body
        }
      }

      Text {
        visible: root.errorCode !== "" || !root.snapshot.allowed
        textFormat: Text.PlainText
        text: root.errorCode !== ""
          ? strings.t("error." + root.errorCode)
          : strings.t("error.unsupported")
        color: Commons.Color.popups.text
        opacity: 0.75
        font.family: Style.font.family
        font.pixelSize: Style.font.body
        wrapMode: Text.Wrap
        width: parent.width
      }

      Text {
        textFormat: Text.PlainText
        text: strings.t("readonly")
        color: Commons.Color.popups.text
        opacity: 0.55
        font.family: Style.font.family
        font.pixelSize: Style.font.body
      }
    }
  }
}
