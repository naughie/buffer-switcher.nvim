# Buffer-switcher

Buffer-switcher is a Neovim plugin for the tab-wise version of `:buffer {bufname}`.


# Requirements

- Neovim 0.13
- Rust (stable) with Cargo


# Install

Once all namespaces in `opts.ns` have registered, `nvim-router.nvim` runs `cargo build --profile nvim-router` and starts the RPC process.

The first build may take a long time.

## Lazy.nvim

### Config

```lua
return {
    -- Dependencies
    { "naughie/my-ui.nvim", lazy = true, opts = {} },

    {
        "naughie/nvim-router.nvim",
        lazy = false,
        opts = function(plugin)
            return {
                plugin_dir = plugin.dir,
                ns = { "my-ui", "buffer-switcher" },
            }
        end,
    },

    {
        "naughie/buffer-switcher.nvim",
        lazy = false,
        opts = function(plugin)
            return {
                plugin_dir = plugin.dir,
                rpc_ns = "buffer-switcher",

                border = {
                    -- Highlight group for the border of floating windows.
                    -- Defaults to FloatBorder
                    hl_group = "FloatBorder",
                },
                -- Override highlight groups.
                -- You see all of the available highlights and their default values in the ./lua/buffer-switcher/highlight.lua.
                hl = {
                    matched = { link = "IncSearch" },
                },

                -- { {mode}, {lhs}, {rhs}, {opts} } (see :h vim.keymap.set())
                -- We accept keys of require('buffer-switcher').fn as {rhs}.
                keymaps = {
                    global = {
                        -- Open the buffer list and enter the insert mode.
                        { 'n', '<Space>b', 'open' },
                    },

                    -- Keymaps on an input window.
                    input = {
                        -- Close the windows.
                        { 'i', '<ESC>', 'close' },

                        -- Open the selected buffer. By default, the highest matched buffer is selected.
                        { 'i', '<CR>', 'open_selected_buf' },
                    },
                },
            }
        end,
    },
}
```

