//! LuaTeX-escape bridge: evaluate `\directlua` bodies in a persistent
//! external `texlua` interpreter (user directive 2026-08-31: "we can assume a
//! lua interpreter is available on devices with texlive installed").
//!
//! First-principles semantics (LuaTeX manual §2.1, §10.3): `\directlua
//! {<general text>}` runs the (fully expanded) body as a Lua chunk in the
//! engine's Lua state — one state for the whole job, so globals persist
//! across calls — and everything the chunk emits through `tex.print` /
//! `tex.sprint` / `tex.write` is inserted into the TeX input stream and
//! read with CURRENT catcodes (`tex.print` as full lines, `tex.sprint` as
//! a partial line).
//!
//! Strategy: **rebind-as-we-emulate** (docs/perfect_kernel/LUA_REBINDING.md).
//! texlua is Lua + TeX's support libraries (kpse, lpeg, md5, pdfe, …) MINUS
//! the engine — its built-in `tex` table holds only run/initialize/finish —
//! so every `tex.*` touchpoint an author's chunk uses is necessarily OUR
//! shim, and the design question per API is only how deep the shim goes:
//! * **translate** — emissions re-enter our pipeline (`tex.print`/`sprint`
//!   retokenized with current catcodes);
//! * **mirror** — state our engine genuinely has is served LIVE over the
//!   pipe (`tex.count`/`tex.dimen` reads AND writes round-trip to the Rust
//!   State via framed `Q`/`A` messages, `service_query`);
//! * **absorb** — intents with no XML-output meaning are accepted and
//!   dropped (`pdf.set*`, `tex.primitives()`); the node/callback layers
//!   (`node.*`, `callback.*` — LuaTeX typesetter internals) stay out of scope
//!   and error visibly rather than pretend, as do `lang.*`, `vf.*` and the
//!   `font.*` calls that need the engine's fonts; `font` mirrors one font,
//!   the current one, whose characters answer `\iffontchar\font`.
//!
//! `require` is rebound through texlua's built-in kpse (plus lualibs, whose
//! `file`/`string` extensions lualatex gets via luaotfload), so texmf-shipped
//! Lua modules (newpax, tkz-elements, …) resolve.
//!
//! Document Lua is untrusted input: the prelude sandboxes it to TeX's defaults
//! (`shell_escape=f`, `openout_any=p`) before any chunk runs. A call lualatex
//! refuses too gets lualatex's values and a `Warning:lua:sandbox`; one only the
//! sandbox refuses, an `Error:lua:sandbox` (OXIDIZED_DESIGN_DIVERGENCES #1081).
//!
//! Process shape: one `texlua` child per conversion thread, spawned on first
//! use with a prelude that loops over length-framed requests on stdin and
//! answers `OK`/`ERR` length-framed responses on stdout, each header carrying
//! the nonce the bridge sent as the child's first line. A std
//! `thread_local!` (destructor RUNS at thread exit, unlike the engine's leaked roots)
//! drops the bridge's ends so the child's `io.read` returns nil and it exits.

use std::{
  cell::RefCell,
  io::{BufRead, BufReader, Write},
  process::{Child, Command, Stdio},
};

use latexml_core::util::pathname::texmf_root_env;

/// The Lua-side server loop. `tex.print(...)` arguments follow the LuaTeX
/// convention: an optional leading catcode-table number (ignored here — the
/// text is retokenized with current catcodes on the TeX side either way),
/// then strings / numbers / arrays of strings.
const LUA_PRELUDE: &str = r#"
-- The sandbox's own helpers, held before any other code runs: document code can
-- replace a global or a library field (string.find, the file methods), never
-- these locals (OXIDIZED_DESIGN_DIVERGENCES #1081).
local type, tostring, tonumber, error, select, next, pcall, ipairs, pairs, assert =
  type, tostring, tonumber, error, select, next, pcall, ipairs, pairs, assert
local setmetatable = setmetatable
local s_find, s_sub, s_gsub, s_gmatch, s_format, s_match =
  string.find, string.sub, string.gsub, string.gmatch, string.format, string.match
local t_concat, t_unpack, t_insert = table.concat, table.unpack, table.insert
local m_floor, os_exit = math.floor, os.exit
-- The protocol's ends and the C functions that use them: the document
-- reaches neither (io.stdout, io.write and print are pointed away below).
local stdin, stdout = io.stdin, io.stdout
local f_read, f_write, f_flush = stdin.read, stdout.write, stdout.flush
-- The bridge's first line, read before any other code loads: every frame header carries it, and the bridge rejects
-- a header without it, so bytes that reach the bridge by any other route are a broken protocol, never a frame.
local NONCE = f_read(stdin, '*l') or ''
-- A frame's length is the bytes that reach the pipe: Windows texlua writes
-- stdout in text mode, each '\n' as '\r\n' (the bridge drops the added '\r').
local CRLF = s_sub(package.config, 1, 1) == '\\'
local function wire_len(s)
  if CRLF then
    local _, newlines = s_gsub(s, '\n', '')
    return #s + newlines
  end
  return #s
end
-- One write per frame, so no frame lands inside another. Built by concatenation: '%s' would ask the string
-- metatable's __tostring, which document code can set.
local function frame(tag, payload)
  f_write(stdout, tag .. ' ' .. NONCE .. ' ' .. s_format('%d', wire_len(payload)) .. '\n' .. payload)
  f_flush(stdout)
end
local buf = {}
local function emit(sep, ...)
  local args = {...}
  local start = 1
  if type(args[1]) == 'number' and #args > 1 then start = 2 end
  for i = start, #args do
    local v = args[i]
    if type(v) == 'table' then
      for _, s in ipairs(v) do buf[#buf+1] = tostring(s) .. sep end
    else
      buf[#buf+1] = tostring(v) .. sep
    end
  end
end
tex = tex or {}
tex.print  = function(...) emit('\n', ...) end
tex.sprint = function(...) emit('', ...) end
tex.write  = tex.sprint
tex.tprint = function(tbl) for _, v in ipairs(tbl) do emit('', t_unpack(v)) end end
-- Live register mirror (rebind-as-we-emulate): texlua has no engine, so
-- tex.count/tex.dimen access round-trips to the Rust State over the pipe as
-- a framed query ('Q <len>' out, 'A <len>' back). Values follow the LuaTeX
-- convention: counts are integers, dimens are scaled points.
local function query(payload)
  frame('Q', payload)
  local header = f_read(stdin, '*l')
  local n = tonumber(header and s_match(header, '%d+')) or 0
  return n > 0 and f_read(stdin, n) or ''
end
local function regtable(kind)
  return setmetatable({}, {
    __index = function(_, k)
      return tonumber(query('get' .. kind .. ' ' .. tostring(k))) or 0
    end,
    __newindex = function(_, k, v)
      query('set' .. kind .. ' ' .. tostring(k) .. ' ' .. tostring(m_floor(v)))
    end})
end
local function regsetter(kind)
  return function(a, b, c)
    if a == 'global' then
      query('set' .. kind .. ' global ' .. tostring(b) .. ' ' .. tostring(m_floor(c)))
    else
      query('set' .. kind .. ' ' .. tostring(a) .. ' ' .. tostring(m_floor(b)))
    end
  end
end
tex.count = regtable('count')
tex.dimen = regtable('dimen')
tex.getcount = function(k) return tex.count[k] end
tex.getdimen = function(k) return tex.dimen[k] end
tex.setcount = regsetter('count')
tex.setdimen = regsetter('dimen')
-- Absorb shims: engine intents with no XML-output meaning are accepted and
-- dropped (witnesses in tests::rebound_engine_intents_absorb_and_resolve).
tex.primitives = function() return {} end
tex.error = function(msg) buf[#buf+1] = '' end
pdf = setmetatable({}, {
  __index = function(_, k)
    if type(k) == 'string' and s_find(k, '^get') then return function() return 0 end end
    return function() end
  end})
texio = { write = function() end, write_nl = function() end }
status = setmetatable({}, {__index = function() return 0 end})
token = token or {}
-- A document's require of an engine library gets the prelude's own.
package.loaded.texio, package.loaded.pdf, package.loaded.status, package.loaded.token = texio, pdf, status, token
package.loaded.tex = tex
package.loaded.node = nil
-- Sandbox (OXIDIZED_DESIGN_DIVERGENCES #1081): document Lua is untrusted input,
-- held to TeX's defaults for it, shell_escape=f (no process runs) and
-- openout_any=p (kpathsea's kpse_out_name_ok: a write only to a relative path
-- with no '..' part and no dotfile), checked on every path component and through
-- no symbolic link; reads stay open (openin_any=a). texlua's
-- --safer/--nosocket/--shell-escape do not restrict a script, so the prelude
-- does it before any document chunk runs. A call lualatex refuses too returns
-- lualatex's values and reports a 'W' frame (a Warning); one only the sandbox
-- refuses reports a 'D' frame (an Error) and raises a Lua error. No record
-- (nor an engine gap's 'G') can be swallowed by a pcall.
-- While the prelude loads lualibs (texmf code, trusted like a format), the
-- originals still answer; the wrappers it captures refuse once the loop starts.
local booting = true
local function deny(what)
  if booting then error(what .. ' is not allowed', 3) end
  local msg = what .. ' is not allowed (document Lua runs sandboxed: no programs, writes only below the job directory)'
  frame('D', msg)
  error(msg, 3)
end
-- An engine layer texlua lacks, which lualatex performs (a font, a language, a typesetter call): a 'G' frame, a
-- Warning:lua:engine, never a refusal, so a chunk that then fails stays the caller's Info.
local function gap(msg)
  if not booting then frame('G', msg) end
end
local function denier(what, original)
  return function(...)
    if booting and original then return original(...) end
    deny(what)
  end
end
-- A name for a refusal message: the document's value is never asked to describe itself, and a long one is cut.
local function shown(name)
  if type(name) ~= 'string' then return '<' .. type(name) .. '>' end
  if #name > 256 then return s_sub(name, 1, 256) .. '... (' .. s_format('%d', #name) .. ' bytes)' end
  return name
end
local symlinkattributes = lfs and lfs.symlinkattributes
-- kpse_out_name_ok under openout_any=p, decided here rather than by texlua's
-- kpse.out_name_ok, which follows the host's texmf.cnf (openout_any=a there
-- allows anything) and checks only the last component for a dotfile. A name
-- refused only by the sandbox's stricter checks, which lualatex would write,
-- returns false, true.
local function out_name_ok(name)
  if type(name) ~= 'string' or name == '' or s_find(name, '\0', 1, true) then return false end
  local path, strict = name, false
  if CRLF then
    -- Windows: '\' separates too; a ':' is a drive or an alternate data stream; '\\?\' and '\\.\' are device paths.
    if s_find(name, '^[\\/][\\/][%?%.][\\/]') or s_find(name, ':', 1, true) then return false end
    path = s_gsub(name, '\\', '/')
  elseif s_find(name, '\\', 1, true) then
    -- Unix: '\' is a filename character; the name checked must be the name the system opens.
    strict = true
  end
  if s_sub(path, 1, 1) == '/' then return false end
  local prefix = nil
  for part in s_gmatch(path, '[^/]+') do
    if part == '..' or (s_sub(part, 1, 1) == '.' and part ~= '.' and part ~= '.tex') then return false end
    -- (Windows drops a component's trailing dots and spaces: 'a.' opens 'a')
    if CRLF and part ~= '.' and s_find(part, '[%. ]$') then strict = true end
    -- No component may be a symbolic link: one made by the source tree could point anywhere.
    prefix = prefix and (prefix .. '/' .. part) or part
    if not strict and symlinkattributes and symlinkattributes(prefix, 'mode') == 'link' then strict = true end
  end
  if strict then return false, true end
  return true
end
-- The name a check judges, for the value a document passes a guarded function.
local function coerced(value, cut)
  if type(value) == 'number' then return tostring(value) end
  local nul = cut and type(value) == 'string' and s_find(value, '\0', 1, true)
  if nul then return s_sub(value, 1, nul - 1) end
  return value
end
-- Whether a mode is held to the write rule: every mode but a read mode ('r', 'rb') or none.
local function writes(mode)
  mode = coerced(mode, true)
  return mode ~= nil and (type(mode) ~= 'string' or s_find(mode, '[wa+]') ~= nil)
end
-- A confined conversion's reads (OXIDIZED_DESIGN_DIVERGENCES #1183) mirror the write rule: a name out_name_ok admits,
-- or an absolute name with no '..' part below one of the read roots the bridge passes; any other is refused ('R').
-- The document's and operator's roots (TREE_ROOTS: no link below them may be followed, as out_name_ok's rule) and the
-- TeX installation's (matched by spelling: a distribution's tree links outside it).
local READ_ROOTS, TREE_ROOTS = nil, nil
do
  local function roots(var)
    local spec = os.getenv(var)
    if not spec then return nil end
    local list = {}
    for root in s_gmatch(spec, '[^\n]+') do list[#list + 1] = root end
    return list
  end
  TREE_ROOTS = roots('LATEXML_LUA_READ_ROOTS')
  if TREE_ROOTS then
    READ_ROOTS = {}
    for _, root in ipairs(TREE_ROOTS) do READ_ROOTS[#READ_ROOTS + 1] = root end
    for _, root in ipairs(roots('LATEXML_LUA_TEX_ROOTS') or {}) do READ_ROOTS[#READ_ROOTS + 1] = root end
  end
end
-- (a relative name is the job directory's, which is a root unless the bridge says otherwise)
local RELATIVE_OK = os.getenv('LATEXML_LUA_NO_RELATIVE') == nil
local function below(path, root)
  local n = #root
  return s_sub(path, 1, n) == root and (#path == n or s_sub(path, n + 1, n + 1) == '/')
end
-- Whether a component of rest below prefix (nil: rest is relative) is a symbolic link.
local function link_below(prefix, rest)
  if not symlinkattributes then return false end
  for part in s_gmatch(rest, '[^/]+') do
    prefix = prefix and (prefix .. '/' .. part) or part
    if symlinkattributes(prefix, 'mode') == 'link' then return true end
  end
  return false
end
local function in_roots(name)
  if not READ_ROOTS or booting then return true end
  if type(name) ~= 'string' or name == '' or s_find(name, '\0', 1, true) then return false end
  if RELATIVE_OK and out_name_ok(name) then return true end
  local path = CRLF and s_gsub(name, '\\', '/') or name
  if not (s_sub(path, 1, 1) == '/' or (CRLF and s_find(path, '^%a:/'))) then return false end
  for part in s_gmatch(path, '[^/]+') do
    if part == '..' then return false end
  end
  for _, root in ipairs(TREE_ROOTS) do
    -- no component below the root may be a link
    if below(path, root) then return not link_below(root, s_sub(path, #root + 1)) end
  end
  for _, root in ipairs(READ_ROOTS) do
    if below(path, root) then return true end
  end
  return false
end
-- A chunk reads files and directories only: a pipe, a socket or a terminal it names (/dev/stdin, /proc/self/fd/0)
-- would wait for input that never comes. A missing name keeps its own error; the null device ends at once.
local attributes = lfs and lfs.attributes
local function reads_as_file(name)
  if booting or not attributes or type(name) ~= 'string' or name == '/dev/null' then return true end
  if CRLF and s_find(name, '^[Nn][Uu][Ll]$') then return true end
  local mode = attributes(name, 'mode')
  return mode == nil or mode == 'file' or mode == 'directory'
end
-- Whether a chunk may open a name for reading.
local function in_name_ok(name) return in_roots(name) and reads_as_file(name) end
-- A refused read answers as a missing file does, so a refusal says nothing of what exists; a refused test of whether
-- a file exists (kpse.find_file, lfs.attributes) is a Warning, as TeX's \IfFileExists is ('P').
local ENOENT = 'No such file or directory'
local function refused(name, probe)
  if in_roots(name) and not reads_as_file(name) then
    frame('W', 'reading ' .. shown(name) .. ' was refused (document Lua reads files and directories only)')
  else
    frame(probe and 'P' or 'R', shown(name))
  end
  return nil, shown(name) .. ': ' .. ENOENT
end
local io_type = io.type
-- (nil and a file handle name no file)
local function name_ok(name)
  return name == nil or io_type(name) ~= nil or in_name_ok(coerced(name))
end
-- (lfs asks about a name or lists it, and reads nothing)
local function listing_ok(name)
  return name == nil or io_type(name) ~= nil or in_roots(coerced(name))
end
-- A refused name as a C function's message for a missing file spells it.
local function given(name) return type(name) == 'string' and name or shown(name) end
-- A C function places a missing file's error at its caller, a wrapper here; tail-called, this places it at the
-- document's call instead, as a direct call and a refusal do.
local function raised(ok, ...)
  if ok then return ... end
  error((...), 2)
end
-- A name kpathsea may be asked for: one with no '..' part that is relative or below a read root.
local function kpse_name_ok(name)
  if not READ_ROOTS or booting then return true end
  if s_find(name, '..', 1, true) then return false end
  return in_roots(name) or not (s_sub(name, 1, 1) == '/' or (CRLF and s_find(name, '^%a:')))
end
-- A program call answers as lualatex --no-shell-escape does (shell_escape=f, which \pdfshellescape and
-- status.shell_escape also read; measured on TL 2025): nil and its message, and os.execute() asks whether a shell
-- exists, 0 (pdftexcmds' \pdf@shellescape, imakeidx: TL manuals derivative, wheelchart, xassoccnt_doc).
local function no_program(what, original, message)
  return function(...)
    if booting and original then return original(...) end
    local command = ...
    if what == 'os.execute' and command == nil then return 0 end
    if type(command) == 'string' then command = '"' .. shown(command) .. '"' else command = shown(command) end
    frame('W', what .. ' ' .. command .. ' was not run (document Lua runs no programs, as lualatex without shell escape)')
    return nil, message
  end
end
for _, name in ipairs({'execute', 'exec', 'spawn'}) do
  os[name] = no_program('os.' .. name, os[name], 'All command execution disabled.')
end
os.kpsepopen = no_program('os.kpsepopen', os.kpsepopen, 'all command execution is disabled')
io.popen = no_program('io.popen', io.popen, 'all command execution is disabled')
for _, name in ipairs({'remove', 'rename', 'tmpname', 'tmpdir', 'setenv'}) do
  os[name] = denier('os.' .. name, os[name])
end
io.tmpfile = denier('io.tmpfile', io.tmpfile)
local io_open, io_output, io_input = io.open, io.output, io.input
-- lualatex's io.open answers a write openout_any=p forbids with a lone nil; a name only the sandbox refuses (a
-- symbolic link, a '\' name) and io.output and gzip.open, which lualatex does not check, are denied.
io.open = function(name, mode)
  local spelled = coerced(name)
  if not writes(mode) and not in_name_ok(spelled) then
    refused(spelled)
    return nil, given(spelled) .. ': ' .. ENOENT, 2
  end
  if writes(mode) then
    local ok, strict = out_name_ok(spelled)
    if strict then deny('writing ' .. shown(spelled)) end
    if not ok then
      if not booting then
        frame('W', 'writing ' .. shown(spelled) .. ' was refused (document Lua writes only below the job directory, as lualatex under openout_any=p)')
      end
      return nil
    end
  end
  return io_open(name, mode)
end
io.output = function(file)
  local spelled = coerced(file)
  if file ~= nil and not io_type(file) and not out_name_ok(spelled) then deny('writing ' .. shown(spelled)) end
  return io_output(file)
end
-- (liolib's opencheckfile: the error for a missing file)
local function not_opened(name)
  return "cannot open file '" .. given(name) .. "' (" .. ENOENT .. ')'
end
io.input = function(file)
  if not name_ok(file) then
    refused(coerced(file))
    error(not_opened(coerced(file)), 2)
  end
  return raised(pcall(io_input, file))
end
local io_lines = io.lines
io.lines = function(name, ...)
  if not name_ok(name) then
    refused(coerced(name))
    error(not_opened(coerced(name)), 2)
  end
  return raised(pcall(io_lines, name, ...))
end
if gzip and gzip.open then
  local gzip_open = gzip.open
  gzip.open = function(name, mode)
    local spelled = coerced(name)
    if writes(mode) and not out_name_ok(spelled) then deny('writing ' .. shown(spelled)) end
    if not writes(mode) and not in_name_ok(spelled) then return refused(spelled) end
    return gzip_open(name, mode)
  end
end
-- The other library functions that read a named file check its name (confined, the C sweep before lualibs refuses
-- every function not known to name none).
do
  local function reads(lib, fname, at)
    local original = lib and lib[fname]
    if type(original) ~= 'function' then return end
    lib[fname] = function(...)
      local name = coerced((select(at, ...)))
      if not in_name_ok(name) then return refused(name) end
      return raised(pcall(original, ...))
    end
  end
  reads(gzip, 'lines', 1)
  reads(zip, 'open', 1)
  reads(pdfe, 'open', 1)
  reads(fontloader, 'open', 1)
  reads(fontloader, 'info', 1)
  reads(fontloader, 'apply_afmfile', 2)
  reads(fontloader, 'apply_featurefile', 2)
  -- (confined, zip.openfile reads the file the name spells, no other; else also the name with an extension, and
  -- without a list of them the library's own: `a/x` names `x` in `a.zip`)
  if zip and type(zip.openfile) == 'function' then
    local openfile = zip.openfile
    zip.openfile = function(name, extensions)
      local spelled, tried = coerced(name), {}
      if not in_name_ok(spelled) then return refused(spelled) end
      if not READ_ROOTS and extensions == nil then return raised(pcall(openfile, name)) end
      if not READ_ROOTS then
        for _, extension in ipairs(type(extensions) == 'table' and extensions or {extensions}) do
          local ext = coerced(extension)
          if type(ext) == 'string' and type(spelled) == 'string' then
            if not in_name_ok(spelled .. ext) then return refused(spelled .. ext) end
            tried[#tried + 1] = ext
          end
        end
      end
      return raised(pcall(openfile, name, tried))
    end
  end
end
-- mplib takes its file finder in the options table: a copy, read raw, carries the
-- sandbox's finder, whatever the document's table does on assignment.
if mplib and mplib.new then
  local mplib_new = mplib.new
  mplib.new = function(options)
    if options ~= nil and type(options) ~= 'table' then deny('mplib.new with a ' .. type(options)) end
    local copy = {}
    if options then for k, v in next, options do copy[k] = v end end
    local find = copy.find_file
    if type(find) ~= 'function' then find = nil end
    copy.find_file = function(name, mode, kind)
      local answer = name
      if find then answer = find(name, mode, kind) end
      local found = coerced(answer)
      -- (an answer that is no name finds no file)
      if type(found) ~= 'string' then return nil end
      if writes(mode) and not out_name_ok(found) then
        frame('D', 'writing ' .. shown(found) .. ' is not allowed (document Lua runs sandboxed)')
        return nil
      end
      if not writes(mode) and not in_name_ok(found) then
        refused(found)
        return nil
      end
      return answer
    end
    return mplib_new(copy)
  end
end
-- img needs the engine's backend: texlua ends on its calls (img.new, img.scan, img.write: a crash).
if img then
  for name, value in pairs(img) do
    if type(value) == 'function' then img[name] = denier('img.' .. name, value) end
  end
end
-- texlua has no engine fonts or typesetter: font mirrors the current font (hologo.sty:1298: hvlogos-doc, derivative);
-- font.id, lang, vf crashed it (babel-bidi-basic.lua:44: lettrine-demo-arabic); other answers warn (OD #1081).
local CURRENT_FONT = 1
local kpse_ready, font_file = false, nil
local function engine_warning(msg)
  gap(msg .. ' (texlua has no TeX engine fonts or typesetter)')
end
local function needs_engine(what)
  return function()
    engine_warning(what .. ' was not run')
    error(what .. " needs the engine's fonts and typesetter (texlua has neither)", 2)
  end
end
-- A table whose fields beyond the mirrored ones read nil, each read a Warning.
local function partial(what, fields)
  return setmetatable(fields, {__index = function(_, key)
    engine_warning(what .. ' has no field ' .. shown(key) .. ' here')
    return nil
  end})
end
local function font_char(_, code)
  if type(code) == 'number' and code >= 0 and code <= 0x10FFFF and code == m_floor(code)
    and query('fontchar ' .. s_format('%d', code)) == '1' then
    return partial('a character of the current font', {})
  end
  return nil
end
local function getfont(id)
  if id == CURRENT_FONT then
    return partial('the current font', {characters = setmetatable({}, {__index = font_char})})
  end
  if type(id) == 'number' and id >= 0 then engine_warning('font ' .. s_format('%.14g', id) .. ' is not known') end
  return nil
end
local engine_font = font
font = {
  current = function(id)
    if id == nil then return CURRENT_FONT end
    engine_warning('font.current(id) was not run')
  end,
  id = function(name)
    if type(name) == 'string' and query('fontid ' .. name) == '1' then
      engine_warning('font.id("' .. shown(name) .. '") names a font whose id is not known; it answers -1')
    end
    return -1
  end,
  getfont = getfont,
  getcopy = getfont,
  fonts = setmetatable({}, {__index = function(_, id) return getfont(id) end,
    __newindex = needs_engine('font.fonts[id] = ...')}),
  max = function() return CURRENT_FONT end,
  nextid = function() return CURRENT_FONT + 1 end,
  each = function()
    engine_warning('font.each lists only the current font')
    local done = false
    return function()
      if done then return nil end
      done = true
      return CURRENT_FONT, getfont(CURRENT_FONT)
    end
  end,
}
-- read_tfm and read_vf read a TFM or VF through kpathsea, as lualatex does, once the program name is set (texlua
-- aborts without one); getparameters and frozen answer nil, as in texlua; define, setfont, ... are a Lua error.
-- Confined, the file is found first (font_file) and read by its path: a refused one answers as a missing one.
local function after_kpse(what, original, formats, missing)
  return function(name, ...)
    if not kpse_ready then return needs_engine(what)() end
    -- (the C function answers any other argument itself)
    if type(name) == 'string' and not reads_as_file(name) then
      refused(name)
      return missing()
    end
    if READ_ROOTS and font_file and type(name) == 'string' then
      local found = font_file(name, formats)
      if not found then return missing() end
      local loaded = original(found, ...)
      if type(loaded) == 'table' and loaded.name == found then loaded.name = name end
      return loaded
    end
    return original(name, ...)
  end
end
local function answers_nil(what)
  return function()
    engine_warning(what .. ' answers nil')
    return nil
  end
end
if type(engine_font) == 'table' then
  for name, value in pairs(engine_font) do
    if font[name] == nil and type(value) == 'function' then
      if name == 'read_tfm' then
        font[name] = after_kpse('font.read_tfm', value, {'ofm', 'tfm'},
          function() error('font loading failed', 3) end)
      elseif name == 'read_vf' then
        font[name] = after_kpse('font.read_vf', value, {'ovf', 'vf'}, function() return nil end)
      elseif name == 'getparameters' or name == 'frozen' then
        font[name] = answers_nil('font.' .. name)
      else
        font[name] = needs_engine('font.' .. name)
      end
    end
  end
end
package.loaded.font = font
for _, lib in ipairs({'lang', 'vf'}) do
  local shim = {}
  if type(_G[lib]) == 'table' then
    for name, value in pairs(_G[lib]) do
      if type(value) == 'function' then shim[name] = needs_engine(lib .. '.' .. name) end
    end
  end
  _G[lib], package.loaded[lib] = shim, shim
end
-- tex.initialize, tex.run and tex.finish (the engine's start, main loop and end) need the engine too.
tex.initialize, tex.run, tex.finish = needs_engine('tex.initialize'), needs_engine('tex.run'), needs_engine('tex.finish')
if lfs then
  -- Each path-taking function's answer for a missing file (LuaTeX's lfs.c), which a refusal gives.
  local function no_information(path)
    return nil, "cannot obtain information from file '" .. given(path) .. "': " .. ENOENT, 2
  end
  local missing = {attributes = no_information, symlinkattributes = no_information,
    isdir = function() return false end, isfile = function() return false end,
    readlink = function() return nil end, shortname = function(path) return path end}
  for name, value in pairs(lfs) do
    if type(value) == 'function' and name == 'dir' then
      lfs.dir = function(path, ...)
        if not listing_ok(path) then
          refused(coerced(path))
          error('cannot open ' .. given(coerced(path)) .. ': ' .. ENOENT, 2)
        end
        return raised(pcall(value, path, ...))
      end
    elseif type(value) == 'function' and missing[name] then
      lfs[name] = function(path, ...)
        if not listing_ok(path) then
          refused(coerced(path), true)
          return missing[name](coerced(path))
        end
        return value(path, ...)
      end
    elseif type(value) == 'function' and name ~= 'currentdir' then
      lfs[name] = denier('lfs.' .. name, value)
    end
  end
end
-- lualatex without shell escape refuses native code too (luatex-core.lua L195-200: an empty loadlib, no C
-- searchers); its values for it are not given yet, so these stay Errors (OXIDIZED_DESIGN_DIVERGENCES #1081).
package.loadlib = denier('package.loadlib', package.loadlib)
local c_path = package.cpath
package.cpath = ''
local function is_native(name)
  return name == 'ffi' or s_find(name, '^socket') ~= nil or s_find(name, '^mime') ~= nil
end
for _, name in ipairs({'ffi', 'socket', 'mime'}) do _G[name] = nil end
for _, registry in ipairs({package.loaded, package.preload}) do
  for name in pairs(registry) do
    if type(name) == 'string' and is_native(name) then registry[name] = nil end
  end
end
if lua then lua.getbytecode, lua.setbytecode, lua.bytecode = nil, nil, nil end
-- Text chunks only: crafted bytecode can break out of any Lua-level sandbox.
local base_load, base_loadfile = load, loadfile
-- (an env passed as nil is still an env: forward it only when given)
local function load_text(chunk, name, mode, ...)
  if select('#', ...) > 0 then return base_load(chunk, name, 't', ...) end
  return base_load(chunk, name, 't')
end
local function loadfile_text(file, mode, ...)
  if file == nil then return load_text('', '=stdin', mode, ...) end
  if not name_ok(file) then
    refused(coerced(file))
    return nil, 'cannot open ' .. given(coerced(file)) .. ': ' .. ENOENT
  end
  if select('#', ...) > 0 then return base_loadfile(file, 't', ...) end
  return base_loadfile(file, 't')
end
load = load_text
loadstring = function(chunk, name) return base_load(chunk, name, 't') end
loadfile = loadfile_text
-- (lbaselib's dofile raises the load's message as it is)
dofile = function(file)
  local chunk, message = loadfile_text(file)
  if not chunk then error(message, 0) end
  return chunk()
end
-- require: the preload table, then Lua files on package.path and (below) the
-- texmf tree via kpse, all text-only; a C module or a network library is denied.
local raw_searchpath = package.searchpath
local DIRSEP = s_sub(package.config, 1, 1)
-- (a template outside the read roots is never searched; each file is judged as searchpath fills it in)
local function searchpath(name, path, sep, rep, ...)
  local file = 'x'
  if READ_ROOTS and type(coerced(name)) ~= 'string' then
    file = nil
  elseif READ_ROOTS then
    file = coerced(name)
    if sep == nil then sep = '.' end
    if rep == nil then rep = DIRSEP end
    local s, r = coerced(sep, true), coerced(rep, true)
    if type(s) ~= 'string' or type(r) ~= 'string' then
      file = nil
    elseif s ~= '' then
      file = s_gsub(file, s_gsub(s, '%p', '%%%0'), function() return r end)
    end
  end
  local templates = {}
  local spec = coerced(path, true)
  for template in s_gmatch(file and type(spec) == 'string' and spec or '', '[^;]+') do
    if in_roots((s_gsub(template, '%?', function() return file end))) then templates[#templates + 1] = template end
  end
  return raw_searchpath(name, t_concat(templates, ';'), sep, rep, ...)
end
package.searchpath = searchpath
local preload = (package.searchers or package.loaders)[1]
local searchers = {
  function(name)
    if type(name) == 'string' and is_native(name) then
      return function() deny('require "' .. shown(name) .. '"') end
    end
    return preload(name)
  end,
  function(name)
    local file, err = searchpath(name, package.path)
    if not file then return err end
    return assert(loadfile_text(file)), file
  end,
}
package.searchers, package.loaders = searchers, searchers
searchers[3] = function(name)
  if searchpath(name, c_path) or searchpath(s_match(name, '^[^.]*'), c_path) then
    return function() deny('loading the C module "' .. shown(name) .. '"') end
  end
  return "\n\tno C modules (document Lua runs sandboxed)"
end
-- The protocol's pipe is the bridge's alone: the document's standard output and
-- input are the null device (its output reaches TeX through tex.print), set before
-- lualibs loads, whose helpers keep what they see (inspect keeps print).
local null_in = io_open(CRLF and 'NUL' or '/dev/null', 'r')
io_output(io.stderr)
if null_in then io_input(null_in) end
io.stdout, io.stdin = io.stderr, null_in
print = function() end
-- Rebind require through texlua's built-in kpse so texmf-shipped Lua modules
-- resolve (newpax, tkz-elements, ...), and load lualibs, which supplies the
-- 'file'/'string'/'table' library extensions lualatex gets via luaotfload.
local load_lualibs = false
if kpse and kpse.set_program_name then
  -- kpathsea runs mktextfm & co for a missing TFM, PK or MF when a texmf.cnf's MKTEX* asks it to; 0 here overrides
  -- that file: no program runs (stricter than lualatex, fail-safe).
  for _, var in ipairs({'MKTEXTFM', 'MKTEXPK', 'MKTEXMF', 'MKTEXTEX', 'MKTEXFMT', 'MKOCP', 'MKOFM'}) do
    os.setenv(var, '0')
  end
  kpse_ready = pcall(kpse.set_program_name, 'luatex')
  if READ_ROOTS then
    -- The file font.read_tfm or read_vf reads, found as LuaTeX's luatex_find_file does (ofm then tfm, ovf then vf):
    -- one through a link in a root that leads out or dangles is refused; one in no root is none, as a missing one.
    local raw_find = kpse.find_file
    local function in_tree(path)
      if not (s_sub(path, 1, 1) == '/' or (CRLF and s_find(path, '^%a:'))) then return RELATIVE_OK end
      for _, root in ipairs(TREE_ROOTS) do
        if below(CRLF and s_gsub(path, '\\', '/') or path, root) then return true end
      end
      return false
    end
    -- (below the job directory, or below the document or operator root an absolute name is under)
    local function through_link(name)
      local path = CRLF and s_gsub(name, '\\', '/') or name
      if not (s_sub(path, 1, 1) == '/' or (CRLF and s_find(path, '^%a:'))) then
        return RELATIVE_OK and link_below(nil, path)
      end
      for _, root in ipairs(TREE_ROOTS) do
        if below(path, root) then return link_below(root, s_sub(path, #root + 1)) end
      end
      return false
    end
    font_file = function(name, formats)
      if not kpse_name_ok(name) then
        refused(name)
        return nil
      end
      for _, format in ipairs(formats) do
        local hit = raw_find(name, format, format == 'ofm' or format == 'tfm')
        if hit then
          if in_name_ok(hit) then return hit end
          if in_tree(hit) then
            refused(name)
            return nil
          end
          return nil
        end
      end
      for _, format in ipairs(formats) do
        if through_link(name) or through_link(name .. '.' .. format) then
          refused(name)
          return nil
        end
      end
      return nil
    end
  end
  -- kpathsea is asked for no '..' or out-of-root name, and a hit outside the roots is none.
  -- (each answer: lookup's all = true gives several, a list is filtered too)
  local function kept_hits(...)
    local kept, n = {}, 0
    for i = 1, select('#', ...) do
      local found = select(i, ...)
      if type(found) == 'table' then
        local list = {}
        for _, file in ipairs(found) do
          if in_roots(file) then list[#list + 1] = file end
        end
        found = list
      elseif type(found) == 'string' and not in_roots(found) then
        found = nil
      end
      if found ~= nil then
        n = n + 1
        kept[n] = found
      end
    end
    if n == 0 then return nil end
    return t_unpack(kept, 1, n)
  end
  local function kpse_reads(original)
    return function(name, ...)
      if not READ_ROOTS then return original(name, ...) end
      local spelled = coerced(name)
      if spelled ~= nil and (type(spelled) ~= 'string' or not kpse_name_ok(spelled)) then
        return refused(spelled, true)
      end
      return kept_hits(original(name, ...))
    end
  end
  for _, fname in ipairs({'find_file', 'lookup', 'readable_file'}) do
    local original = kpse[fname]
    if type(original) == 'function' then kpse[fname] = kpse_reads(original) end
  end
  if READ_ROOTS then
    -- expand_path lists the directories that exist: one the document spells outside the roots is refused, and one
    -- a variable leads outside them is left out, whether or not it exists.
    local function expand_reads(original)
      return function(spec, ...)
        local spelled = coerced(spec)
        if spelled == nil then return original(spec, ...) end
        if type(spelled) ~= 'string' then
          refused(spelled, true)
          return ''
        end
        for element in s_gmatch(spelled, CRLF and '[^;]+' or '[^:;]+') do
          local dir = s_gsub(s_gsub(element, '^!!', ''), '/+$', '')
          if dir ~= '' and not s_find(dir, '[$~{]') and not kpse_name_ok(dir) then
            refused(element, true)
            return ''
          end
        end
        local kept = {}
        for dir in s_gmatch(original(spec, ...) or '', CRLF and '[^;]+' or '[^:]+') do
          if in_roots(dir) then kept[#kept + 1] = dir end
        end
        return t_concat(kept, CRLF and ';' or ':')
      end
    end
    if type(kpse.expand_path) == 'function' then kpse.expand_path = expand_reads(kpse.expand_path) end
    -- kpse.new's object answers through the same checks; its other methods name no file.
    local kpse_new = kpse.new
    if type(kpse_new) == 'function' then
      local pure = {'default_texmfcnf', 'expand_braces', 'expand_var', 'in_name_ok', 'in_name_ok_silent_extended',
        'init_prog', 'out_name_ok', 'out_name_ok_silent_extended', 'record_input_file', 'record_output_file',
        'show_path', 'var_value', 'version'}
      kpse.new = function(...)
        local raw = kpse_new(...)
        if raw == nil then return nil end
        local object = {}
        local function call(fname) return function(...) return raw[fname](raw, ...) end end
        local function method(f) return function(_, ...) return f(...) end end
        for _, fname in ipairs(pure) do object[fname] = method(call(fname)) end
        for _, fname in ipairs({'find_file', 'lookup', 'readable_file'}) do
          object[fname] = method(kpse_reads(call(fname)))
        end
        object.expand_path = method(expand_reads(call('expand_path')))
        return object
      end
    end
  end
  local find_file = kpse.find_file
  t_insert(searchers, function(name)
    -- LuaTeX's own kpse loader reads a dotted name as a path (pgf.gd.trees.library).
    local f = find_file((s_gsub(name, '%.', '/')), 'lua') or find_file(name, 'lua')
    if f then return assert(loadfile_text(f)), f end
    return "\n\tno texmf module '" .. shown(name) .. "' (kpse)"
  end)
  load_lualibs = true
end
-- Confined (OXIDIZED_DESIGN_DIVERGENCES #1183), a C function texlua gives a document stays only when it names no file
-- (KEEP; the ones that do are wrapped above, in Lua): any other answers an Error, so a function a later texlua adds
-- reads nothing. lualibs, loaded next, captures the same functions.
if READ_ROOTS then
  local getinfo, s_dump = debug and debug.getinfo, string.dump
  local function is_c(f)
    if getinfo then return getinfo(f, 'S').what == 'C' end
    return not pcall(s_dump, f)
  end
  local function unconfined(what, original)
    return function(...)
      if booting then return original(...) end
      local msg = what .. ' is not available in a confined conversion (it could read outside the read roots)'
      frame('D', msg)
      error(msg, 2)
    end
  end
  local function set(names)
    local t = {}
    for name in s_gmatch(names, '%S+') do t[name] = true end
    return t
  end
  local ALL = {}
  local KEEP = {
    _G = set('assert collectgarbage error getmetatable ipairs module next pairs pcall rawequal rawget rawlen rawset '
      .. 'require select setmetatable tonumber tostring type unpack xpcall'),
    io = set('close flush read type write'),
    os = set('clock date difftime exit getenv gettimeofday setlocale sleep socketgettime socketsleep time times uname'),
    kpse = set('check_permission default_texmfcnf expand_braces expand_var in_name_ok in_name_ok_silent_extended '
      .. 'init_prog out_name_ok out_name_ok_silent_extended record_input_file record_output_file set_program_name '
      .. 'show_path var_value version'),
    lfs = set('currentdir'),
    package = set('seeall'),
    zip = set('close type'),
    gzip = set('close'),
    fontloader = set('close fields to_table'),
    pdfe = set('arraytotable close closestream dictionarytotable getarray getboolean getbox getcatalog getdictionary '
      .. 'getfromarray getfromdictionary getfromreference getfromstream getinfo getinteger getmemoryusage getname '
      .. 'getnofobjects getnofpages getnumber getpage getpages getsize getstatus getstream getstring gettrailer '
      .. 'getversion new openstream pagestotable readfromstream readwholestream type unencrypt'),
    mplib = set('char_depth char_height char_width execute fields finish get_boolean get_number get_numeric get_path '
      .. 'get_string pen_info solve_path statistics version'),
  }
  for name in s_gmatch('bit32 callback coroutine fio lpeg lua math mbox md5 pdfscanner sha2 sio string table unicode '
    .. 'utf8 zlib', '%S+') do
    KEEP[name] = ALL
  end
  local seen, lib_of = {[_G] = true}, {}
  if debug then seen[debug] = true end
  -- (a library is known by its table, under _G or package.loaded)
  for name in next, KEEP do
    for _, t in ipairs({rawget(_G, name), package.loaded[name]}) do
      if type(t) == 'table' then lib_of[t] = lib_of[t] or name end
    end
  end
  local function sweep(lib, t)
    if seen[t] then return end
    seen[t] = true
    lib = lib_of[t] or lib
    local keep = KEEP[lib]
    if keep == ALL then return end
    for key, value in next, t do
      if type(value) == 'function' then
        if not (keep and keep[key]) and is_c(value) then t[key] = unconfined(lib .. '.' .. tostring(key), value) end
      elseif type(value) == 'table' and type(key) == 'string' then
        sweep(lib .. '.' .. key, value)
      end
    end
  end
  for lib in next, KEEP do
    if lib ~= '_G' and type(_G[lib]) == 'table' then sweep(lib, _G[lib]) end
  end
  for key, value in next, _G do
    if type(value) == 'function' then
      if not KEEP._G[key] and is_c(value) then _G[key] = unconfined(tostring(key), value) end
    elseif type(value) == 'table' and type(key) == 'string' and key ~= 'package' then
      sweep(key, value)
    end
  end
  sweep('package', package)
end
if load_lualibs then pcall(require, 'lualibs') end
-- debug reaches the upvalues the wrappers above hold (the raw io.open, ...).
debug, package.loaded.debug = nil, nil
-- An error value's text, asked of no metamethod (tostring would run the document's __tostring).
local function error_text(value)
  local kind = type(value)
  if kind == 'string' then return value end
  if kind == 'number' then return s_format('%.14g', value) end
  return '(error object is a ' .. kind .. ' value)'
end
booting = false
while true do
  local header = f_read(stdin, '*l')
  if not header then os_exit(0) end
  local n = tonumber(header)
  if not n then os_exit(1) end
  local chunk = f_read(stdin, n)
  f_read(stdin, '*l')
  buf = {}
  local out, tag
  local f, err = load_text(chunk)
  if f then
    local ok, rterr = pcall(f)
    if ok then
      out, tag = t_concat(buf), 'OK'
    else
      out, tag = error_text(rterr), 'ERR'
    end
  else
    out, tag = error_text(err), 'ERR'
  end
  frame(tag, out)
end
"#;

/// The bridge's ends of the protocol. On Unix one socket carries both directions: unlike a pipe's, its ends cannot be
/// opened again by a name (`/proc/self/fd/0`, open(2) ENXIO).
#[cfg(unix)]
type ToChild = std::os::unix::net::UnixStream;
#[cfg(unix)]
type FromChild = std::os::unix::net::UnixStream;
#[cfg(not(unix))]
type ToChild = std::process::ChildStdin;
#[cfg(not(unix))]
type FromChild = std::process::ChildStdout;

/// Start `cmd` with the protocol on its stdin and stdout. The command is dropped here: it keeps the child's end of the
/// socket open, and a read from an ended child would then wait for ever.
#[cfg(unix)]
fn start(mut cmd: Command) -> std::io::Result<(Child, ToChild, FromChild)> {
  use std::os::{fd::OwnedFd, unix::net::UnixStream};
  let (ours, theirs) = UnixStream::pair()?;
  let from_child = ours.try_clone()?;
  cmd
    .stdin(Stdio::from(OwnedFd::from(theirs.try_clone()?)))
    .stdout(Stdio::from(OwnedFd::from(theirs)));
  let child = cmd.spawn()?;
  Ok((child, ours, from_child))
}
#[cfg(not(unix))]
fn start(mut cmd: Command) -> std::io::Result<(Child, ToChild, FromChild)> {
  let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
  match (child.stdin.take(), child.stdout.take()) {
    (Some(to_child), Some(from_child)) => Ok((child, to_child, from_child)),
    _ => {
      let _ = child.kill();
      let _ = child.wait();
      Err(std::io::ErrorKind::BrokenPipe.into())
    },
  }
}

struct LuaProc {
  /// The child, registered so a timeout or memory exit (which runs no destructor) kills it too; dropping the guard
  /// kills and reaps it.
  child:   Option<latexml_core::watchdog::KillOnExit>,
  stdin:   ToChild,
  stdout:  BufReader<FromChild>,
  /// A private prelude copy (`Prelude::Own`), removed with the process.
  prelude: Option<std::path::PathBuf>,
  /// This interpreter's frame nonce (`session_nonce`), sent as its first line.
  nonce:   String,
}

/// This thread's interpreter for the current conversion (`reset_session` ends it: a persistent worker converts its
/// papers on one thread, and LuaTeX starts each job with a fresh Lua state in the job's directory).
#[derive(Default)]
struct LuaSlot {
  proc_:       Option<LuaProc>,
  /// texlua could not be started (reported once per conversion as "texlua not available").
  unavailable: bool,
  /// Interpreters that ended mid-conversion (a crash, a broken frame); each is respawned up to `MAX_RESTARTS`.
  ended:       u32,
}

/// Restarts per conversion after an interpreter ends; past them, later chunks are not evaluated.
const MAX_RESTARTS: u32 = 3;
/// The longest frame the bridge reads: a length past it is a broken protocol, not output.
const MAX_FRAME: usize = 64 << 20;
/// The refusals of each severity a chunk reports one by one, by count and by bytes; the rest are counted in a summary
/// per severity.
const MAX_DENIALS: usize = 20;
const MAX_DENIAL_BYTES: usize = 64 << 10;

thread_local! {
  static LUA: RefCell<LuaSlot> = RefCell::new(LuaSlot::default());
}

/// Ends this thread's interpreter and forgets its restarts: called at each conversion's start
/// (`Converter::initialize_session`), so no Lua state or working directory carries over to the next paper.
pub fn reset_session() { LUA.with(|slot| *slot.borrow_mut() = LuaSlot::default()); }

impl Drop for LuaProc {
  fn drop(&mut self) {
    // The guard kills and reaps the child, so no zombie outlives the thread.
    drop(self.child.take());
    if let Some(path) = self.prelude.take() {
      let _ = std::fs::remove_file(path);
    }
  }
}

fn content_hash(text: &str) -> u64 {
  text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
    (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
  })
}

/// Where the prelude script is: the file shared by this user's processes, or a private copy the
/// process removes when its interpreter ends.
enum Prelude {
  Shared(std::path::PathBuf),
  Own(std::path::PathBuf),
}

/// The prelude script on disk: `latexml_lua_prelude_<uid>_<content hash>.lua` in the temp dir, shared
/// by this user's processes and used only when it is a regular file (not a link) of this user holding
/// exactly the prelude — the temp dir is world-writable, and a planted or truncated file would run as
/// this user. Written aside under a name no other writer uses (a pid and a counter; a name left by an
/// earlier process of the same pid is skipped) and renamed into place, so a concurrent reader never
/// sees a partial file; where the shared name cannot be taken, the private copy is used and removed
/// with the interpreter (`LuaProc`'s drop).
fn prelude_file() -> Option<Prelude> {
  use std::io::Write;
  static WRITES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
  let dir = std::env::temp_dir();
  let hash = content_hash(LUA_PRELUDE);
  let (own, mut file) = (0..64).find_map(|_| {
    let own = dir.join(format!(
      "latexml_lua_prelude_{hash:016x}.{}.{}.lua",
      std::process::id(),
      WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o644);
    match options.open(&own) {
      Ok(file) => Some(Some((own, file))),
      Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => None,
      Err(_) => Some(None),
    }
  })??;
  if file.write_all(LUA_PRELUDE.as_bytes()).is_err() {
    let _ = std::fs::remove_file(&own);
    return None;
  }
  drop(file);
  #[cfg(unix)]
  let owner = {
    use std::os::unix::fs::MetadataExt;
    std::fs::symlink_metadata(&own).ok()?.uid()
  };
  #[cfg(not(unix))]
  let owner = 0;
  let shared = dir.join(format!("latexml_lua_prelude_{owner}_{hash:016x}.lua"));
  let is_ours = |path: &std::path::Path| {
    std::fs::symlink_metadata(path).is_ok_and(|meta| {
      #[cfg(unix)]
      let same_owner = std::os::unix::fs::MetadataExt::uid(&meta) == owner;
      #[cfg(not(unix))]
      let same_owner = true;
      meta.is_file() && same_owner
    })
  };
  if is_ours(&shared) && std::fs::read(&shared).is_ok_and(|bytes| bytes == LUA_PRELUDE.as_bytes()) {
    let _ = std::fs::remove_file(&own);
    return Some(Prelude::Shared(shared));
  }
  if std::fs::rename(&own, &shared).is_ok() {
    return Some(Prelude::Shared(shared));
  }
  Some(Prelude::Own(own))
}

/// The environment variables the texlua child keeps: the program and library search (`PATH`, `LD_LIBRARY_PATH`,
/// `DYLD_*`, Windows' system ones), kpathsea's (`TEXMF*`, `KPATHSEA*`, the `*INPUTS`/`*FONTS` format paths), the user's home (`TEXMFHOME`), the
/// locale, the reproducible-date clock and the temp dir. Windows' variable names are case-insensitive, and its usual
/// spellings are mixed-case (`Path`, `SystemRoot`, `windir`), so there a name is matched in upper case.
fn child_env_allowed(name: &str) -> bool {
  let name = if cfg!(windows) {
    std::borrow::Cow::Owned(name.to_ascii_uppercase())
  } else {
    std::borrow::Cow::Borrowed(name)
  };
  let name = name.as_ref();
  const EXACT: &[&str] = &[
    "PATH",
    "HOME",
    "LANG",
    "LANGUAGE",
    "SOURCE_DATE_EPOCH",
    "FORCE_SOURCE_DATE",
    "TMPDIR",
    "TMP",
    "TEMP",
    "SYSTEMROOT",
    "WINDIR",
    "SYSTEMDRIVE",
    "USERPROFILE",
    "HOMEDRIVE",
    "HOMEPATH",
    "APPDATA",
    "LOCALAPPDATA",
    "PATHEXT",
    "TEXCONFIG",
    "TEXFORMATS",
    "TEXPOOL",
    "TEXPSHEADERS",
    "TEXFONTMAPS",
    "LD_LIBRARY_PATH",
  ];
  EXACT.contains(&name)
    || name.starts_with("DYLD_")
    || name.starts_with("LC_")
    || name.starts_with("TEXMF")
    || name.starts_with("KPATHSEA")
    || name.ends_with("INPUTS")
    || name.ends_with("FONTS")
}

/// A per-interpreter frame nonce: 128 bits of SipHash keyed by the standard library's random `RandomState` keys,
/// over the pid, the clock and a counter. The prelude reads it before any other code loads; a chunk never sees it.
fn session_nonce() -> String {
  use std::hash::{BuildHasher, Hasher};
  static SPAWNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
  let state = std::collections::hash_map::RandomState::new();
  let count = SPAWNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
  let clock = std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .map_or(0, |since| since.as_nanos());
  let word = |half: u64| {
    let mut hasher = state.build_hasher();
    hasher.write_u64(half);
    hasher.write_u32(std::process::id());
    hasher.write_u128(clock);
    hasher.write_u64(count);
    hasher.finish()
  };
  format!("{:016x}{:016x}", word(0), word(1))
}

fn spawn() -> Option<LuaProc> {
  // `texlua` takes a script FILE (its `-e` is not lua's inline-chunk flag) — materialize the
  // prelude in the temp dir, named by its owner and content: one file shared by this user's processes
  // and version-safe (a per-process name was never removed, and one-shot runs and test processes left ~98,000
  // of them, exhausting `/tmp`'s inodes).
  let (prelude_path, prelude) = match prelude_file()? {
    Prelude::Shared(path) => (path, None),
    Prelude::Own(path) => (path.clone(), Some(path)),
  };
  let mut cmd = Command::new("texlua");
  cmd
    .arg(&prelude_path)
    .stderr(Stdio::null())
    // Untrusted Lua sees only what the texmf lookup and the locale need, not the worker's environment.
    .env_clear()
    .envs(std::env::vars_os().filter(|(name, _)| name.to_str().is_some_and(child_env_allowed)))
    // The TEXMF roots without a trailing separator, as every TeX tool is given them (issue #950).
    .envs(
      texmf_root_env()
        .into_iter()
        .filter(|(name, _)| child_env_allowed(name)),
    );
  // LuaTeX job semantics: chunks resolve relative files against the
  // document's directory (witness newpax/newpax — `newpax.writenewpax
  // ("doc-input1")` reads the PDFs shipped next to the manual).
  let source_dir = latexml_core::state::lookup_string("SOURCEDIRECTORY");
  if !source_dir.is_empty() && std::path::Path::new(&source_dir).is_dir() {
    cmd.current_dir(&source_dir);
  }
  // A confined conversion's read roots (OXIDIZED_DESIGN_DIVERGENCES #1183), which the prelude holds its reads to; no
  // environment search path (`TEXINPUTS`, `TFMFONTS`, `TEXPSHEADERS`, ...) is passed on, as kpathsea would search it.
  if let Some((tree, tex)) = latexml_core::util::pathname::read_roots() {
    for (name, _) in std::env::vars_os() {
      let name = name.to_string_lossy();
      if latexml_core::util::pathname::is_kpse_path_var(&name) {
        cmd.env_remove(name.as_ref());
      }
    }
    cmd
      .env("LATEXML_LUA_READ_ROOTS", tree.join("\n"))
      .env("LATEXML_LUA_TEX_ROOTS", tex.join("\n"));
    // (relative names are the job directory's, a root unless it is missing)
    if !std::path::Path::new(&source_dir).is_dir()
      || !latexml_core::util::pathname::read_allowed(&source_dir)
    {
      cmd.env("LATEXML_LUA_NO_RELATIVE", "1");
    }
  }
  let Ok((child, stdin, stdout)) = start(cmd) else {
    if let Some(path) = prelude {
      let _ = std::fs::remove_file(path);
    }
    return None;
  };
  let mut proc_ = LuaProc {
    child: Some(latexml_core::watchdog::kill_on_exit(child)),
    stdin,
    stdout: BufReader::new(stdout),
    prelude,
    nonce: session_nonce(),
  };
  let line = format!("{}\n", proc_.nonce);
  if proc_.stdin.write_all(line.as_bytes()).is_err() {
    return None;
  }
  Some(proc_)
}

/// Service one live tex-state query from the Lua side (the mirror half of
/// rebind-as-we-emulate): `get{count,dimen} <key>` reads a register from the
/// engine State, `set{count,dimen} [global] <key> <value>` writes one. Keys
/// are numeric register indices (`tex.count[255]` → `\count255`) or
/// `\countdef`'d names (`tex.count.scratchcounter` → `\scratchcounter`).
/// Counts answer as integers, dimens in scaled points (LuaTeX convention).
/// Unknown ops or lookup failures answer "0" — the pre-mirror stub value —
/// so a chunk probing state we don't model degrades exactly as before.
fn service_query(payload: &str) -> String {
  use latexml_core::{
    common::{dimension::Dimension, number::Number},
    definition::{argument::ArgWrap, register::RegisterValue},
    state,
  };
  let mut it = payload.split_whitespace();
  let op = it.next().unwrap_or("");
  let mut key = it.next().unwrap_or("");
  // `fontid <name>`: whether `\<name>` is a font identifier (`\font\tenln=line10`), read-only; the probe interns no
  // name (a document's names would stay in the arena for good).
  if let Some(name) = payload.strip_prefix("fontid ") {
    let font = latexml_core::common::arena::get(format!("fontinfo_\\{name}")).is_some_and(|key| {
      state::with_value_sym(key, |font| matches!(font, Some(state::Stored::Font(_))))
    });
    return if font { "1" } else { "0" }.to_string();
  }
  // `fontchar <code>`: the prelude's `font` mirror asks whether the current font has a character, read-only.
  if op == "fontchar" {
    let code = key.parse::<i64>().unwrap_or(-1);
    let has = crate::etex::font_has_char(&latexml_core::T_CS!("\\font"), code);
    return if has { "1" } else { "0" }.to_string();
  }
  let global = key == "global";
  if global {
    key = it.next().unwrap_or("");
  }
  let (cs, params) = match key.parse::<i64>() {
    Ok(n) => {
      let reg = if op.ends_with("dimen") {
        "\\dimen"
      } else {
        "\\count"
      };
      (reg.to_string(), vec![ArgWrap::Number(Number(n))])
    },
    Err(_) => (format!("\\{key}"), Vec::new()),
  };
  match op {
    "getcount" | "getdimen" => match state::lookup_register(&cs, params).ok().flatten() {
      Some(RegisterValue::Number(n)) => n.0.to_string(),
      Some(RegisterValue::Dimension(d)) => d.0.to_string(),
      _ => "0".to_string(),
    },
    "setcount" | "setdimen" => {
      let value: i64 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
      let rv = if op == "setdimen" {
        RegisterValue::Dimension(Dimension(value))
      } else {
        RegisterValue::Number(Number(value))
      };
      let scope = global.then_some(state::Scope::Global);
      let _ = state::assign_register(&cs, rv, scope, params);
      String::new()
    },
    _ => "0".to_string(),
  }
}

/// Execute one Lua chunk in this thread's persistent interpreter.
///
/// `Ok(text)` is everything the chunk `tex.print`ed (to be retokenized with
/// current catcodes by the caller); `Err(msg)` is a load/runtime Lua error or
/// bridge unavailability ("texlua not available" — callers degrade to a no-op
/// expansion, matching what the document would get from a TeX engine without
/// Lua). Each call the sandbox refused is a `Warning` where lualatex refuses it too and an `Error` otherwise; a
/// chunk that fails after such a `Warning`, and an interpreter that ended mid-chunk (its output lost), are an `Error`
/// (the outer `Err`, should one escalate to a Fatal).
pub fn lua_exec(chunk: &str) -> latexml_core::common::error::Result<Result<String, String>> {
  let framed = exec_framed(chunk);
  use crate::prelude::*;
  let failed_after_refusal = framed.failed_after_refusal();
  for refusal in framed.denials.shown {
    match refusal.kind {
      Refused::Sandbox => Error!("lua", "sandbox", refusal.message),
      Refused::AsLualatex => Warn!("lua", "sandbox", refusal.message),
      Refused::EngineGap => Warn!("lua", "engine", refusal.message),
    }
  }
  let unlisted =
    |n: usize| format!("{n} more calls the sandbox refused in this chunk are not listed");
  if framed.denials.errors.more > 0 {
    Error!("lua", "sandbox", unlisted(framed.denials.errors.more));
  }
  if framed.denials.warnings.more > 0 {
    Warn!("lua", "sandbox", unlisted(framed.denials.warnings.more));
  }
  if framed.denials.gaps.more > 0 {
    Warn!(
      "lua",
      "engine",
      format!(
        "{} more calls texlua has no engine for in this chunk are not listed",
        framed.denials.gaps.more
      )
    );
  }
  if let Some(ended) = framed.ended {
    Error!("lua", "interpreter", ended);
  } else if let Some(failure) = failed_after_refusal {
    Error!("lua", "sandbox", failure);
  }
  Ok(framed.result)
}

/// One chunk's run: its result, the sandbox's refusals and engine gaps ('D', 'W', 'G' frames,
/// OXIDIZED_DESIGN_DIVERGENCES #1081) — returned
/// apart, as a pcall in the chunk can swallow the Lua error, never the record — and the report of an interpreter
/// that ended during it.
struct Framed {
  result:  Result<String, String>,
  denials: Denials,
  ended:   Option<String>,
}

impl Framed {
  /// The Error for a chunk whose Lua error followed a call refused with lualatex's values: it used that call's nil
  /// (`io.popen(cmd):read()`) and is lost, as under lualatex (rc=1). An engine gap alone does not count (lualatex
  /// performs that call), nor a chunk whose 'D' refusal is already its Error (a 'D' call raises the Lua error); any
  /// other chunk's Lua error stays the caller's Info.
  fn failed_after_refusal(&self) -> Option<String> {
    let refused_as_error = self.denials.errors.listed + self.denials.errors.more > 0;
    match (&self.result, &self.denials.first_warning, &self.ended) {
      (Err(failure), Some(call), None) if !refused_as_error => Some(format!(
        "the chunk failed after the sandbox refused {call}: {failure}"
      )),
      _ => None,
    }
  }
}

/// A chunk's refusals and engine gaps in order: the first `MAX_DENIALS` of each kind (within `MAX_DENIAL_BYTES` each)
/// kept, the rest counted, so a flood of Warnings never hides an Error.
#[derive(Default)]
struct Denials {
  shown:         Vec<Refusal>,
  errors:        Budget,
  warnings:      Budget,
  gaps:          Budget,
  /// The first call refused with lualatex's values, named should the chunk then fail.
  first_warning: Option<String>,
}

/// One kind's share of a chunk's refusal record.
#[derive(Default)]
struct Budget {
  listed: usize,
  bytes:  usize,
  more:   usize,
}

/// One refused call or engine gap.
struct Refusal {
  kind:    Refused,
  message: String,
}

/// A frame's kind of refusal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Refused {
  /// 'D': only the sandbox refuses the call (lualatex would perform it), an `Error:lua:sandbox`.
  Sandbox,
  /// 'W': lualatex refuses it too, and the call returned lualatex's values, or it would read a pipe, a socket or a
  /// terminal, which answers as a missing file; a `Warning:lua:sandbox`.
  AsLualatex,
  /// 'G': an engine layer texlua lacks and lualatex performs; a `Warning:lua:engine`.
  EngineGap,
}

impl Denials {
  fn push(&mut self, kind: Refused, message: String) {
    if kind == Refused::AsLualatex && self.first_warning.is_none() {
      // The prelude's 'W' message is `<call> was not run (…)` or `writing <name> was refused (…)`.
      let call = message
        .rsplit_once(" was ")
        .map_or(message.as_str(), |(call, _)| call);
      self.first_warning = Some(call.to_string());
    }
    let budget = match kind {
      Refused::Sandbox => &mut self.errors,
      Refused::AsLualatex => &mut self.warnings,
      Refused::EngineGap => &mut self.gaps,
    };
    if budget.listed < MAX_DENIALS && budget.bytes + message.len() <= MAX_DENIAL_BYTES {
      budget.listed += 1;
      budget.bytes += message.len();
      self.shown.push(Refusal { kind, message });
    } else {
      budget.more += 1;
    }
  }
}

/// A frame header's tag and length: `<tag> <nonce> <length>`, with this interpreter's nonce (a header without it
/// came from no prelude frame, OXIDIZED_DESIGN_DIVERGENCES #1081) and a length the bridge reads.
fn parse_header<'h>(header: &'h str, nonce: &str) -> Result<(&'h str, usize), FrameError> {
  let mut fields = header.trim_end().splitn(3, ' ');
  let (tag, sent, len) = (fields.next(), fields.next(), fields.next());
  match (tag, len.map(str::parse::<usize>)) {
    (Some(tag), Some(Ok(n))) if sent == Some(nonce) && n <= MAX_FRAME => Ok((tag, n)),
    _ if sent == Some(nonce) => Err(FrameError::Protocol(format!(
      "a frame header '{}'",
      header.trim_end()
    ))),
    _ => Err(FrameError::Protocol(
      "output that is not a frame (no session nonce)".to_string(),
    )),
  }
}

/// Why a frame exchange failed: the pipe (the child ended) or a frame no prelude writes.
enum FrameError {
  Io(std::io::Error),
  Protocol(String),
}

impl From<std::io::Error> for FrameError {
  fn from(e: std::io::Error) -> Self { FrameError::Io(e) }
}

/// Sends `chunk` and reads frames up to its final `OK`/`ERR`, servicing `Q`ueries and collecting refusals (`D`, `W`)
/// and engine gaps (`G`).
fn exchange(
  p: &mut LuaProc,
  chunk: &str,
  denials: &mut Denials,
) -> Result<(bool, String), FrameError> {
  use std::io::Read;
  p.stdin.write_all(format!("{}\n", chunk.len()).as_bytes())?;
  p.stdin.write_all(chunk.as_bytes())?;
  p.stdin.write_all(b"\n")?;
  p.stdin.flush()?;
  // The chunk may interleave 'Q'uery frames (live tex-state reads/writes)
  // before its final OK/ERR frame — service each against engine State.
  loop {
    let mut header = String::new();
    (&mut p.stdout).take(64).read_line(&mut header)?;
    if header.is_empty() {
      return Err(FrameError::Io(std::io::ErrorKind::UnexpectedEof.into()));
    }
    let (tag, n) = parse_header(&header, &p.nonce)?;
    let mut body = vec![0u8; n];
    p.stdout.read_exact(&mut body)?;
    let mut body = String::from_utf8_lossy(&body).into_owned();
    if cfg!(windows) {
      // Undo the text-mode stdout: drop the `\r` written before each `\n` (a `\r\n` the chunk printed came
      // through as `\r\r\n`, and stays `\r\n`).
      body = body.replace("\r\n", "\n");
    }
    match tag {
      "D" => denials.push(Refused::Sandbox, body),
      "W" => denials.push(Refused::AsLualatex, body),
      "G" => denials.push(Refused::EngineGap, body),
      "R" => latexml_core::util::pathname::refuse(&body),
      "P" => latexml_core::util::pathname::probing(|| latexml_core::util::pathname::refuse(&body)),
      "Q" => {
        let answer = service_query(&body);
        p.stdin
          .write_all(format!("A {}\n", answer.len()).as_bytes())?;
        p.stdin.write_all(answer.as_bytes())?;
        p.stdin.flush()?;
      },
      "OK" => return Ok((true, body)),
      "ERR" => return Ok((false, body)),
      _ => return Err(FrameError::Protocol(format!("a frame tagged '{tag}'"))),
    }
  }
}

fn exec_framed(chunk: &str) -> Framed {
  let mut framed = Framed {
    result:  Ok(String::new()),
    denials: Denials::default(),
    ended:   None,
  };
  // (a speculative run is undone, the interpreter's globals could not be: `\\author{First\\luaexec{n=(n or 0)+1}}`, which a second
  // `\\author` replaces, left its count for the body's `\\luaexec{tex.print(n or 0)}`, lualatex's 0)
  if latexml_core::gullet::in_speculative_digestion() {
    framed.result = Err("a speculative run evaluates no Lua".to_string());
    return framed;
  }
  LUA.with(|slot| {
    let mut slot = slot.borrow_mut();
    if slot.unavailable {
      framed.result = Err("texlua not available".to_string());
      return;
    }
    if slot.ended > MAX_RESTARTS {
      framed.result = Err(format!(
        "texlua ended {} times in this conversion",
        slot.ended
      ));
      return;
    }
    if slot.proc_.is_none() {
      slot.proc_ = spawn();
      if slot.proc_.is_none() {
        slot.unavailable = true;
        framed.result = Err("texlua not available".to_string());
        return;
      }
    }
    // Windows texlua reads stdin in text mode: a `\r\n` arrives as `\n`, one byte short of the frame's count, so
    // it is sent as the `\n` it would read (the prelude's `wire_len` covers the other direction).
    let chunk: std::borrow::Cow<str> = if cfg!(windows) {
      chunk.replace("\r\n", "\n").into()
    } else {
      chunk.into()
    };
    let Some(proc_) = slot.proc_.as_mut() else {
      return;
    };
    framed.result = match exchange(proc_, &chunk, &mut framed.denials) {
      Ok((true, body)) => Ok(body),
      Ok((false, body)) => Err(body),
      Err(error) => {
        // The interpreter ended (a crash, `os.exit`) or broke the protocol: its output is lost and its state gone.
        // Dropping it kills and reaps the child; the next chunk starts a fresh one, up to MAX_RESTARTS times.
        let ended = slot.proc_.take();
        slot.ended += 1;
        let why = match error {
          FrameError::Io(e) => {
            // A closed pipe is a child that is ending: say how (`signal: 11 (SIGSEGV)`, `exit status: 0`).
            let status = ended
              .and_then(|mut p| p.child.take())
              .and_then(|child| child.finish(std::time::Duration::from_millis(500)));
            // The code is spelled the same on every platform (`ExitStatus`'s Display says "exit code: 3" on
            // Windows, "exit status: 3" on Unix); a Unix signal keeps Display's "signal: 11 (SIGSEGV)".
            match status {
              Some(status) => match status.code() {
                Some(code) => format!("the texlua interpreter ended (exit status: {code})"),
                None => format!("the texlua interpreter ended ({status})"),
              },
              None => format!("the texlua interpreter ended ({e})"),
            }
          },
          FrameError::Protocol(what) => format!("the texlua interpreter sent {what}"),
        };
        let next = if slot.ended > MAX_RESTARTS {
          "; later chunks are not evaluated"
        } else {
          "; the next chunk starts a fresh interpreter"
        };
        framed.ended = Some(format!(
          "{why}: this chunk's output and the Lua state are lost{next}"
        ));
        Err(why)
      },
    };
  });
  framed
}

#[cfg(test)]
mod tests {
  fn lua_exec(chunk: &str) -> Result<String, String> { super::exec_framed(chunk).result }

  /// A frame header is accepted only with this interpreter's nonce and a length within `MAX_FRAME`; bytes without
  /// the nonce (a header a chunk forged, or stray output) are a broken protocol whatever their tag.
  #[test]
  fn frame_headers_carry_the_session_nonce() {
    use super::{FrameError, parse_header};
    let nonce = super::session_nonce();
    assert_eq!(nonce.len(), 32);
    assert_ne!(nonce, super::session_nonce());
    let accepted = |header: &str| match parse_header(header, &nonce) {
      Ok((tag, n)) => Some(format!("{tag} {n}")),
      Err(FrameError::Protocol(_)) => None,
      Err(FrameError::Io(e)) => panic!("{e}"),
    };
    assert_eq!(accepted(&format!("D {nonce} 7\n")).as_deref(), Some("D 7"));
    assert_eq!(
      accepted(&format!("OK {nonce} 0\r\n")).as_deref(),
      Some("OK 0")
    );
    assert_eq!(accepted("OK 7\n"), None);
    assert_eq!(accepted("D 0123456789abcdef0123456789abcdef 7\n"), None);
    assert_eq!(accepted(&format!("OK {nonce} 99999999999\n")), None);
    assert_eq!(accepted(&format!("OK {nonce}\n")), None);
  }

  /// The texlua child's environment allowlist: the search path, kpathsea's and the locale's variables pass, a
  /// variable outside the list does not; on Windows a name matches in any case (`Path` is PATH there).
  #[test]
  fn child_env_allowlist_matches_names_as_the_host_does() {
    use super::child_env_allowed;
    for kept in [
      "PATH",
      "TEXMFHOME",
      "KPATHSEA_DEBUG",
      "BIBINPUTS",
      "LC_ALL",
      "SYSTEMROOT",
    ] {
      assert!(child_env_allowed(kept), "{kept}");
    }
    for dropped in [
      "LATEXML_SECLUA_PROBE",
      "AWS_SECRET_ACCESS_KEY",
      "SSH_AUTH_SOCK",
    ] {
      assert!(!child_env_allowed(dropped), "{dropped}");
    }
    for spelled in ["Path", "SystemRoot", "windir", "Temp", "TexmfHome"] {
      assert_eq!(child_env_allowed(spelled), cfg!(windows), "{spelled}");
    }
  }

  fn texlua_present() -> bool {
    let runs = latexml_core::util::pathname::tex_tool_command("texlua")
      .arg("--version")
      .output()
      .is_ok_and(|o| o.status.success());
    if !runs {
      latexml_core::util::test_skip::skip_this("no texlua that runs");
    }
    runs
  }

  /// Chunk execution, persistent globals across calls, print vs sprint
  /// line semantics, and Lua-error reporting. Self-skips (green) without a
  /// host texlua — note the CI trimmed-TeX-Live trap: a green run here does
  /// not by itself prove the bridge ran.
  #[test]
  fn bridge_executes_and_persists_state() {
    if !texlua_present() {
      return;
    }
    assert_eq!(lua_exec("x = 6*7").as_deref(), Ok(""));
    assert_eq!(lua_exec("tex.print(x)").as_deref(), Ok("42\n"));
    assert_eq!(
      lua_exec("tex.sprint('a')  tex.sprint('b')").as_deref(),
      Ok("ab")
    );
    // Leading catcode-table number is ignored per LuaTeX convention.
    assert_eq!(lua_exec("tex.sprint(0, 'c')").as_deref(), Ok("c"));
    assert!(lua_exec("this is not lua").is_err());
    // The state survives an error.
    assert_eq!(lua_exec("tex.print(x)").as_deref(), Ok("42\n"));
  }

  /// Rebind-as-we-emulate shims for engine intents texlua itself cannot carry
  /// (its built-in `tex` table holds only run/initialize/finish — every
  /// `tex.*` an author's chunk touches is OUR shim, so the only question is
  /// how deep each shim goes; docs/perfect_kernel/LUA_REBINDING.md).
  /// Witnesses (TL2025 doc corpus, clean-lualatex slice):
  ///   derivative/derivative — `pdf.setmajorversion(2)` backend intent,
  ///     meaningless for XML output → absorb (accept, do nothing);
  ///   abntexto/abntexto + abntexto-uece — `tex.primitives()` feeds a
  ///     listings texcs highlight list → absorb as an empty table (the
  ///     loop body degrades to "no extra highlighted names", no error);
  ///   newpax/newpax — `require("newpax")` resolves a texmf-shipped Lua
  ///     module → rebind require through texlua's built-in kpse (plus
  ///     lualibs, which supplies the `file` library lualatex gets from
  ///     luaotfload; measured 89 ms one-time load).
  #[test]
  fn rebound_engine_intents_absorb_and_resolve() {
    if !texlua_present() {
      return;
    }
    assert_eq!(
      lua_exec("pdf.setmajorversion(2) pdf.setminorversion(0)").as_deref(),
      Ok("")
    );
    assert_eq!(
      lua_exec("for k,v in pairs(tex.primitives()) do tex.print(k, v .. ',') end").as_deref(),
      Ok("")
    );
    // texmf Lua-module resolution — only meaningful where kpse can see the
    // module (trimmed-TL CI hosts self-skip, same trap as the bridge test).
    let newpax_installed = latexml_core::util::pathname::tex_tool_command("kpsewhich")
      .arg("newpax.lua")
      .output()
      .is_ok_and(|o| o.status.success() && !o.stdout.is_empty());
    if newpax_installed {
      assert_eq!(
        lua_exec("local ok = pcall(require, 'newpax') tex.sprint(ok and 'R1' or 'R0')").as_deref(),
        Ok("R1")
      );
    }
  }

  /// A chunk's Lua error after a refusal with lualatex's values is an Error naming the call; after an engine gap alone
  /// (lualatex performs that call: LUAFONT's `font.define`) it is not; with both, the refusal decides. Each kind keeps
  /// its own budget of `MAX_DENIALS`.
  #[test]
  fn engine_gaps_do_not_escalate() {
    use super::{Denials, Framed, MAX_DENIALS, Refused};
    let failed = |frames: &[(Refused, &str)]| {
      let mut denials = Denials::default();
      for (kind, message) in frames {
        denials.push(*kind, message.to_string());
      }
      Framed {
        result: Err("attempt to index a nil value".to_string()),
        denials,
        ended: None,
      }
      .failed_after_refusal()
    };
    let gap = (Refused::EngineGap, "font.define needs the TeX engine");
    let popen = (
      Refused::AsLualatex,
      "io.popen \"echo hi\" was not run (document Lua runs no programs)",
    );
    let remove = (Refused::Sandbox, "os.remove is not allowed");
    assert_eq!(failed(&[gap]), None);
    assert_eq!(failed(&[popen, remove]), None);
    assert_eq!(
      failed(&[gap, popen]).as_deref(),
      Some(
        "the chunk failed after the sandbox refused io.popen \"echo hi\": attempt to index a nil value"
      )
    );
    let mut denials = Denials::default();
    for _ in 0..MAX_DENIALS + 3 {
      denials.push(Refused::EngineGap, "g".to_string());
    }
    denials.push(Refused::Sandbox, "d".to_string());
    assert_eq!(
      (denials.shown.len(), denials.gaps.more, denials.errors.more),
      (MAX_DENIALS + 1, 3, 0)
    );
  }

  #[test]
  fn sandbox_denies_io_tmpfile() {
    if !texlua_present() {
      return;
    }
    super::reset_session();
    let res = lua_exec("local f = io.tmpfile() if f then f:close() end");
    assert!(
      res.is_err(),
      "io.tmpfile() must be denied by the document Lua sandbox, got: {res:?}"
    );
  }
}
