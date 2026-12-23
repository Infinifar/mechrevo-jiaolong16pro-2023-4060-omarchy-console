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
      keyboardModes: Array.isArray(data.keyboard_modes) && data.keyboard_modes.length > 0
        ? data.keyboard_modes.map(String)
        : ["cyclic", "fixed"],
      issues: Array.isArray(data.issues) ? data.issues.map(String) : []
    }
  } catch (error) {
    return { ok: false, code: "invalid_json" }
  }
}

function profileIcon(profile) {
  if (profile === "low-power" || profile === "power-saver") return "󰌪"
  if (profile === "balanced") return "󰊚"
  if (profile === "balanced-performance" || profile === "performance") return "󰓅"
  return "󰂄"
}

function profileKey(profile) {
  if (profile === "low-power" || profile === "power-saver") return "quiet"
  if (profile === "balanced") return "balanced"
  if (profile === "balanced-performance" || profile === "performance") return "performance"
  return ""
}

function profileIconKey(key) {
  if (key === "quiet") return "󰌪"
  if (key === "balanced") return "󰊚"
  if (key === "performance") return "󰓅"
  return "󰂄"
}

function ppdProfile(key) {
  if (key === "quiet") return "power-saver"
  if (key === "balanced") return "balanced"
  if (key === "performance") return "performance"
  return ""
}

function sysfsProfile(key) {
  if (key === "quiet") return "low-power"
  if (key === "balanced") return "balanced"
  if (key === "performance") return "performance"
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

function parseHelperResult(raw) {
  try {
    var parsed = JSON.parse(String(raw || ""))
    if (!parsed || typeof parsed !== "object") return { ok: false, code: "invalid_response" }
    if (parsed.ok === true) {
      return {
        ok: true,
        warning: parsed.data && parsed.data.warning ? String(parsed.data.warning) : ""
      }
    }
    var error = parsed.error || {}
    return {
      ok: false,
      code: String(error.code || "invalid_response"),
      message: String(error.message || "")
    }
  } catch (error) {
    return { ok: false, code: "invalid_json" }
  }
}

function lastLine(text) {
  var lines = String(text || "").trim().split("\n")
  return lines.length > 0 ? lines[lines.length - 1].trim() : ""
}
