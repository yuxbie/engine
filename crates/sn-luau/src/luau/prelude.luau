--!nonstrict
-- Engine API implemented in Luau. Anything that has to *yield* belongs here, because a Rust
-- callback cannot yield across the C boundary.
--
-- Receives `native` from Rust: { spawn, defer, delay, cancel, time }.
-- Returns the table that Rust keeps in the registry as "sn.prelude".

local native = ...

local yield = coroutine.yield
local running = coroutine.running

---------------------------------------------------------------------------------- task library
local task = {}
task.spawn = native.spawn
task.defer = native.defer
task.delay = native.delay
task.cancel = native.cancel

function task.wait(seconds)
	return yield("wait", seconds or 0)
end

-- Parallel Luau is not simulated; these exist so ported code runs unchanged.
function task.synchronize() end
function task.desynchronize() end

local function wait(seconds)
	local elapsed = task.wait(seconds)
	return elapsed, native.time()
end

local function legacy_spawn(f, ...)
	return task.delay(0, f, ...)
end

local function legacy_delay(seconds, f)
	task.delay(seconds, f)
end

------------------------------------------------------------------------------------ signals
-- `signal:Wait()` is resolved by RBXScriptSignal's __index (see signals.rs).
local function signal_wait(signal)
	local thread = running()
	signal:Once(function(...)
		native.spawn(thread, ...)
	end)
	return yield("signal")
end

------------------------------------------------------------------------- Luau-side methods
-- methods[ClassName][MemberName] = function(self, ...)
local methods = {
	Instance = {},
	Debris = {},
}

function methods.Instance.WaitForChild(self, name, timeout)
	local child = self:FindFirstChild(name)
	if child then
		return child
	end
	local waited = 0
	while not child do
		waited += task.wait()
		child = self:FindFirstChild(name)
		if timeout and waited >= timeout then
			return nil
		end
	end
	return child
end

function methods.Debris.AddItem(self, item, lifetime)
	task.delay(lifetime or 10, function()
		pcall(function()
			item:Destroy()
		end)
	end)
end

return {
	task = task,
	wait = wait,
	spawn = legacy_spawn,
	delay = legacy_delay,
	signal_wait = signal_wait,
	methods = methods,
	-- One userdata per Instance so `==` and table keys work; entries vanish with the last reference.
	instances = setmetatable({}, { __mode = "v" }),
}
