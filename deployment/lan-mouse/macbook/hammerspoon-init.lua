local enableScript = "/Users/dmitry.medvedev/scripts/lan-mouse/enable_remap.sh"

local EDGE_X = 1919
local EDGE_TOL = 5
local DELTA = 150
local COOLDOWN_SEC = 2.0
local PERIOD = 1.0

local function nearEdge(x)
  return math.abs(x - EDGE_X) <= EDGE_TOL
end

local function execQuiet(path)
  hs.execute("'" .. path .. "' >/dev/null 2>&1")
end

local wasEdge = false
local lastFire = 0

-- ВАЖНО: сохраняем таймер в глобал, чтобы GC не собрал
_G.lanMouseEnableTimer = hs.timer.doEvery(PERIOD, function()
  local x = hs.mouse.absolutePosition().x

  if nearEdge(x) then
    wasEdge = true
    return
  end

  if wasEdge then
    local dx = EDGE_X - x
    local now = os.time()
    if dx >= DELTA and (now - lastFire) >= COOLDOWN_SEC then
      lastFire = now
      wasEdge = false
      execQuiet(enableScript)
    end
  end
end)
