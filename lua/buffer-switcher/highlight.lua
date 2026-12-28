local M = {}

local api = vim.api

local default_hl = {
    cursor = { link = "CursorLine" },
    matched = { link = "Search" },
    frame = { link = "FloatBorder" },
    frame_title = { link = "Normal" },
}

local hl_names = {
    cursor = "BufferSwitcherCursor",
    matched = "BufferSwitcherMatched",
    frame = "BufferSwitcherFrame",
    frame_title = "BufferSwitcherFrameTitle",
}
M.hl_groups = hl_names

function M.set_highlight_groups(opts)
    for key, hl in pairs(hl_names) do
        if opts and opts[key] then
            api.nvim_set_hl(0, hl, opts[key])
        elseif default_hl[key] then
            api.nvim_set_hl(0, hl, default_hl[key])
        end
    end
end

return M
