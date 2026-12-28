local api = vim.api
local router = require("nvim-router")
local ui = require("my-ui")

local M = { fn = {} }
local rpc

for _, method in ipairs({ "open", "open_selected_buf", "select_next", "select_prev", "close" }) do
    M.fn[method] = function() rpc.notify(method, api.nvim_get_current_tabpage()) end
end

local function on_buffer(role, buf)
    if role ~= "input" then return end
    api.nvim_create_autocmd("TextChangedI", {
        buffer = buf,
        callback = function()
            rpc.notify("rank", api.nvim_get_current_tabpage(), buf,
                api.nvim_buf_get_lines(buf, 0, 1, false)[1] or "")
        end,
    })
end

local bind_buffer
bind_buffer, M.setup_buf = ui.buffer_bindings(M.fn, on_buffer)

function M.define_keymaps(keymaps)
    if not keymaps then return end

    for _, args in ipairs(keymaps.global or {}) do
        local opts = vim.tbl_extend("force", { silent = true }, args[4] or {})
        vim.keymap.set(args[1], args[2], M.fn[args[3]] or args[3], opts)
    end

    bind_buffer("results", keymaps.results)
    bind_buffer("input", keymaps.input)
end

local function snapshot()
    local rows = {}
    for _, buf in ipairs(api.nvim_list_bufs()) do
        rows[#rows + 1] = { buf, api.nvim_buf_get_name(buf), vim.bo[buf].buflisted, api.nvim_buf_is_loaded(buf) }
    end
    return api.nvim_get_current_tabpage(), rows
end

function M.setup(opts)
    opts = opts or {}
    local dir = opts.plugin_dir or vim.fn.fnamemodify(debug.getinfo(1, "S").source:sub(2), ":p:h:h:h")

    -- Events queued during the build must follow the initial snapshot.
    local tab, rows = snapshot()

    local client, err = router.register({
        path = dir .. "/rust",
        handlers = { { ns = opts.rpc_ns or "buffer-switcher", handler = "Handler" } },
        on_start = function()
            rpc.notify("border", ui.border(opts.border))
            if rows then
                rpc.notify("startup", tab, rows)
                rows = nil
            else
                rpc.notify("startup", snapshot())
            end
        end,
    })
    if not client then
        vim.notify("buffer-switcher: " .. err, vim.log.levels.ERROR)
        return nil, err
    end

    rpc = client
    require("buffer-switcher.highlight").set_highlight_groups(opts.hl)
    M.define_keymaps(opts.keymaps)

    local group = api.nvim_create_augroup("Naughie_buffer-switcher", { clear = true })
    api.nvim_create_autocmd("TabClosed", {
        group = group,
        callback = function() rpc.notify("tabs", api.nvim_list_tabpages()) end,
    })
    api.nvim_create_autocmd({ "BufEnter", "BufFilePost", "TabNewEntered" }, {
        group = group,
        callback = function(ev)
            rpc.notify("visit", api.nvim_get_current_tabpage(), ev.buf,
                api.nvim_buf_get_name(ev.buf), vim.bo[ev.buf].buflisted, ev.event == "BufFilePost")
        end,
    })
    api.nvim_create_autocmd({ "BufDelete", "BufWipeout" }, {
        group = group,
        callback = function(ev) rpc.notify("forget", ev.buf) end,
    })
    api.nvim_create_autocmd("TabLeave", {
        group = group,
        callback = M.fn.close,
    })
end

return M
