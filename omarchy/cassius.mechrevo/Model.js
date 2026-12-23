.pragma library

function parseStatus(raw) {
  try {
    var parsed = JSON.parse(String(raw || ""))
    if (!parsed || parsed.ok !== true || !parsed.data) return { ok: false, code: "invalid_response" }
    var data = parsed.data
    return {
      ok: true,
      allowed: data.allowed === true,
      profile: String(data.profile || ""),
      profileChoices: Array.isArray(data.profile_choices) ? data.profile_choices.map(String) : [],
      brightness: data.brightness === null || data.brightness === undefined ? null : Number(data.brightness),
      maxBrightness: data.max_brightness === null || data.max_brightness === undefined ? null : Number(data.max_brightness),
      keyboardMode: String(data.keyboard_mode || ""),
      issues: Array.isArray(data.issues) ? data.issues.map(String) : []
    }
  } catch (error) {
    return { ok: false, code: "invalid_json" }
  }
}

function profileIcon(profile) {
  if (profile === "low-power") return "󰌪"
  if (profile === "balanced") return "󰊚"
  if (profile === "balanced-performance" || profile === "performance") return "󰓅"
  return "󰂄"
}

function profileKey(profile) {
  if (profile === "low-power") return "quiet"
  if (profile === "balanced") return "balanced"
  if (profile === "balanced-performance" || profile === "performance") return "performance"
  return ""
}

function profileLabel(profile, strings) {
  var key = profileKey(profile)
  if (key === "") return strings.t("profile.unknown")
  return strings.t("profile." + key)
}

function modeLabel(mode, strings) {
  switch (mode) {
    case "off": return strings.t("mode.off")
    case "cyclic": return strings.t("mode.cyclic")
    case "fixed": return strings.t("mode.fixed")
    case "custom": return strings.t("mode.custom")
    default: return strings.t("mode.unknown")
  }
}

function brightnessLabel(brightness, maxBrightness, strings) {
  if (brightness === null || maxBrightness === null) return strings.t("value.unknown")
  return strings.t("brightness.value").arg(brightness).arg(maxBrightness)
}

function statusText(status) {
  if (status === true) return "ok"
  if (status === false) return "blocked"
  return "unknown"
}
