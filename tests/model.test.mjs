import assert from "node:assert/strict"
import fs from "node:fs"
import vm from "node:vm"

const source = fs.readFileSync(
  new URL("../omarchy/cassius.mechrevo/Model.js", import.meta.url),
  "utf8"
).replace(/^\.pragma library\s*/, "")

const context = vm.createContext({})
vm.runInContext(source, context)

const catalog = {
  "profile.quiet": "Quiet",
  "profile.balanced": "Balanced",
  "profile.performance": "Performance",
  "profile.unknown": "Unknown",
  "mode.off": "Off",
  "mode.cyclic": "Cyclic",
  "mode.fixed": "Fixed",
  "mode.custom": "Custom",
  "mode.unknown": "Unknown",
  "brightness.value": "%1 / %2",
  "value.unknown": "Unknown"
}

// QString.arg() is provided by QML; mirror it with a String-like wrapper.
function makeString(text) {
  const value = new String(text)
  value.arg = (replacement) => makeString(String(text).replace(/%\d/, replacement))
  return value
}

const strings = { t: (key) => makeString(catalog[key] || key) }

assert.equal(context.profileKey("low-power"), "quiet")
assert.equal(context.profileKey("power-saver"), "quiet")
assert.equal(context.profileKey("balanced"), "balanced")
assert.equal(context.profileKey("balanced-performance"), "performance")
assert.equal(context.profileKey("performance"), "performance")
assert.equal(context.profileKey("unexpected"), "")

assert.equal(context.ppdProfile("quiet"), "power-saver")
assert.equal(context.ppdProfile("balanced"), "balanced")
assert.equal(context.ppdProfile("performance"), "performance")
assert.equal(context.sysfsProfile("quiet"), "low-power")

assert.equal(context.profileIcon("low-power"), "󰌪")
assert.equal(context.profileIcon("power-saver"), "󰌪")
assert.equal(context.profileIcon("balanced"), "󰊚")
assert.equal(context.profileIcon("balanced-performance"), "󰓅")
assert.equal(context.profileIconKey("performance"), "󰓅")
assert.equal(String(context.profileLabel("low-power", strings)), "Quiet")
assert.equal(String(context.profileLabel("performance", strings)), "Performance")
assert.equal(String(context.modeLabel("cyclic", strings)), "Cyclic")
assert.equal(String(context.modeLabel("bogus", strings)), "Unknown")
assert.equal(String(context.brightnessLabel(2, 3, strings)), "2 / 3")
assert.equal(String(context.brightnessLabel(null, 3, strings)), "Unknown")

const status = context.parseStatus(JSON.stringify({
  ok: true,
  data: {
    allowed: true,
    profile: "balanced",
    profile_choices: ["balanced", "low-power"],
    brightness: 2,
    max_brightness: 3,
    keyboard_mode: "fixed",
    keyboard_modes: ["cyclic", "fixed"],
    issues: []
  }
}))
assert.equal(status.ok, true)
assert.equal(status.profile, "balanced")
assert.equal(JSON.stringify(status.profileChoices), JSON.stringify(["balanced", "low-power"]))
assert.equal(status.brightness, 2)
assert.equal(status.keyboardMode, "fixed")
assert.equal(JSON.stringify(status.keyboardModes), JSON.stringify(["cyclic", "fixed"]))
assert.equal(context.parseStatus("not json").ok, false)
assert.equal(context.parseStatus(JSON.stringify({ ok: false })).code, "invalid_response")

const applied = context.parseHelperResult(JSON.stringify({
  ok: true,
  data: { warning: "write returned EIO" }
}))
assert.equal(applied.ok, true)
assert.equal(applied.warning, "write returned EIO")

const refused = context.parseHelperResult(JSON.stringify({
  ok: false,
  error: { code: "dmi_mismatch", message: "nope" }
}))
assert.equal(refused.ok, false)
assert.equal(refused.code, "dmi_mismatch")
assert.equal(context.parseHelperResult("").ok, false)
assert.equal(context.lastLine("first\nlast\n"), "last")

console.log("model.test.mjs: OK")
